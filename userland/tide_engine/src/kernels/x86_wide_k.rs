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
    super::x86::ahead(w);
    let (sc, mn) = q4_k::scales_mins(&w[4..16]);
    let eight = _mm_cvtsi64_si128(i64::from_le_bytes(sc));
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
    let mins = _mm_cvtsi64_si128(i64::from_le_bytes(mn));
    // SAFETY: `bsums[..16]` is sixteen readable i16, as the 256-bit load
    // reads, and the load has no alignment rule.
    let sums = unsafe { _mm256_loadu_si256(bsums[..16].as_ptr().cast()) };
    let mins = _mm256_cvtepu8_epi16(_mm_unpacklo_epi8(mins, mins));
    let imin = super::x86::hsum256(_mm256_madd_epi16(sums, mins));
    (_mm512_reduce_add_epi32(tree(steps)), imin)
}

/// The two multipliers of the block by F16C, which widens f16 exactly. F16C
/// sets the quiet bit of a signalling NaN where `f16_to_f32` keeps it, but the
/// first multiply quiets it on both ways, so the output of the row is the same.
#[target_feature(enable = "avx512f,avx512bw,avx2,f16c")]
fn multipliers(w: &[u8]) -> (f32, f32) {
    let both = u32::from_le_bytes([w[0], w[1], w[2], w[3]]);
    let f = _mm_cvtph_ps(_mm_cvtsi32_si128(both as i32));
    (_mm_cvtss_f32(f), _mm_cvtss_f32(_mm_shuffle_ps::<1>(f, f)))
}

#[target_feature(enable = "avx512f,avx512bw,avx2,f16c")]
fn q4_k_simd(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
    let mut acc = 0f32;
    let blocks =
        row.chunks_exact(q4_k::BLOCK).zip(qs.chunks_exact(256)).zip(bsums.chunks_exact(16));
    for (((w, a), s), da) in blocks.zip(d) {
        let (isum, imin) = q4_k_isums(w, a, s);
        let (dw, mw) = multipliers(w);
        super::fold::q4_k_step(&mut acc, isum, imin, dw, mw, *da);
    }
    acc
}

// Handed out only in the tables of classes `kernels` hands out after CPUID
// says AVX-512BW is present and the OS saves its registers.
pub(super) fn q4_k_row(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
    // SAFETY: reached only through a class `kernels` checked this CPU runs.
    unsafe { q4_k_simd(row, d, qs, bsums) }
}
