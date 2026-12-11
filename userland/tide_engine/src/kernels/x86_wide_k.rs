// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.
//! The 512-bit K-quant kernels' steps, and Q4_K (Q6_K are in
//! `x86_wide_q6`): one set for every class with AVX-512BW, AVX-512, VNNI
//! and AMX one row at a time. VNNI has nothing for them, and compiled with
//! it a compiler fuses the multiply of each step and add into vpdpwssd and
//! chains the steps on its latency, measured slower. Each 64-byte step
//! loads its weights and activations whole where they lie together and
//! takes its scales from one vpermw (`x86_wide_spread`).

use super::fold::fold_q4_k;
use super::x86::load256;
use super::x86_wide_spread as spread;
use crate::quant::q4_k;
use core::arch::x86_64::*;

/// The byte products, each i16 pair sum times the scale of its lane in
/// `scales`. No pair sum saturates: an unsigned operand is at most 63 and a
/// signed one at most 128 in magnitude; the scales fit an i8.
#[target_feature(enable = "avx512f,avx512bw,avx2,f16c")]
pub(super) fn scaled(u: __m512i, a: __m512i, scales: __m512i) -> __m512i {
    _mm512_madd_epi16(_mm512_maddubs_epi16(u, a), scales)
}

/// Two 256-bit halves as one register, `lo` in the low half.
#[target_feature(enable = "avx512f,avx512bw,avx2,f16c")]
pub(super) fn join(lo: __m256i, hi: __m256i) -> __m512i {
    _mm512_inserti64x4::<1>(_mm512_castsi256_si512(lo), hi)
}

/// 64 bytes from the front of `b`.
#[target_feature(enable = "avx512f,avx512bw,avx2,f16c")]
pub(super) fn load512(b: &[u8]) -> __m512i {
    let b = &b[..64];
    // SAFETY: `b` is 64 readable bytes, and the load has no alignment rule.
    unsafe { _mm512_loadu_si512(b.as_ptr().cast()) }
}

/// 64 signed bytes from the front of `a`, as `load512` reads bytes.
#[target_feature(enable = "avx512f,avx512bw,avx2,f16c")]
pub(super) fn load512_i8(a: &[i8]) -> __m512i {
    let a = &a[..64];
    // SAFETY: `a` is 64 readable bytes, and the load has no alignment rule.
    unsafe { _mm512_loadu_si512(a.as_ptr().cast()) }
}

/// How many blocks ahead `ahead` asks for. A decoding step reads every
/// weight once, and one thread does not keep enough loads in flight to
/// read at the rate of the memory on its own; twelve blocks, measured, cover
/// the latency of the memory of this host, rows running on into the next.
pub(super) const AHEAD: usize = 12;

/// Asks for every cache line of the block `AHEAD` past the one at `w`, a
/// byte every 64 through it: the last line asked for reaches at least 63
/// bytes short of the end of the block, which the first line of the next block
/// covers. The weights of a row are so on their way from memory while this
/// block computes. A prefetch past
/// the weights' end reads nothing it is not given.
#[target_feature(enable = "avx512f,avx512bw,avx2,f16c")]
pub(super) fn ahead(w: &[u8]) {
    for far in (AHEAD * w.len()..(AHEAD + 1) * w.len()).step_by(64) {
        // SAFETY: a prefetch is a hint: it neither faults nor reads into
        // the program, whatever the address; wrapping_add makes no claim
        // the address is in the slice.
        unsafe { _mm_prefetch::<_MM_HINT_T0>(w.as_ptr().wrapping_add(far).cast()) };
    }
}

/// The four steps of a block summed as a tree, so no step waits on the one
/// before it.
#[target_feature(enable = "avx512f,avx512bw,avx2,f16c")]
pub(super) fn tree(s: [__m512i; 4]) -> __m512i {
    _mm512_add_epi32(_mm512_add_epi32(s[0], s[1]), _mm512_add_epi32(s[2], s[3]))
}

/// The block scale and its minimums' sum. Run c of the 128 nibble
/// bytes (32 bytes at 16 + 32c) holds group 2c in its low nibbles and
/// group 2c+1 in its high ones, whose activations lie together at
/// 64c: the run is broadcast to both halves and the high half
/// shifted down under a mask, so no step shuffles across lanes.
#[target_feature(enable = "avx512f,avx512bw,avx2,f16c")]
fn q4_k_isums(w: &[u8], a: &[i8], bsums: &[i16]) -> (i32, i32) {
    ahead(w);
    let (sc, mn) = q4_k::scales_mins(&w[4..16]);
    // SAFETY: `sc` is eight readable bytes, as the 64-bit load reads.
    let eight = unsafe { _mm_loadl_epi64(sc.as_ptr().cast()) };
    let scales = _mm512_castsi128_si512(_mm_cvtepu8_epi16(eight));
    let mask = _mm512_set1_epi8(0x0f);
    let mut steps = [_mm512_setzero_si512(); 4];
    for (c, step) in steps.iter_mut().enumerate() {
        let run = _mm512_broadcast_i64x4(load256(&w[16 + 32 * c..]));
        let both = _mm512_mask_srli_epi16::<4>(run, 0xffff_0000, run);
        let q = _mm512_and_si512(both, mask);
        *step = scaled(q, load512_i8(&a[64 * c..]), spread::q4_k(scales, c));
    }
    // The minimums' sum in one multiply: each minimum widened twice over,
    // group g beside its activation sum, the pairs summed in i32 lanes.
    // SAFETY: `mn` is eight readable bytes and `bsums[..16]` sixteen
    // readable i16; neither load has an alignment rule.
    let (mins, sums) = unsafe {
        (_mm_loadl_epi64(mn.as_ptr().cast()), _mm256_loadu_si256(bsums[..16].as_ptr().cast()))
    };
    let mins = _mm256_cvtepu8_epi16(_mm_unpacklo_epi8(mins, mins));
    let imin = super::x86::hsum256(_mm256_madd_epi16(sums, mins));
    (_mm512_reduce_add_epi32(tree(steps)), imin)
}

#[target_feature(enable = "avx512f,avx512bw,avx2,f16c")]
fn q4_k_simd(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
    fold_q4_k!(row, d, qs, bsums, |w, a, s| q4_k_isums(w, a, s))
}

// Handed out only in the tables of classes `kernels` hands out after CPUID
// says AVX-512BW is present and the OS saves its registers.
pub(super) fn q4_k_row(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
    // SAFETY: reached only through a class `kernels` checked this CPU runs.
    unsafe { q4_k_simd(row, d, qs, bsums) }
}
