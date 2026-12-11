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
//! Loads and reductions the x86 classes share.

pub(super) mod shuffle;

use core::arch::x86_64::*;

/// 32 bytes from the front of `b` into a 256-bit register.
#[target_feature(enable = "avx2")]
pub fn load256(b: &[u8]) -> __m256i {
    let b = &b[..32];
    // SAFETY: `b` is 32 readable bytes, and the load has no alignment rule.
    unsafe { _mm256_loadu_si256(b.as_ptr().cast()) }
}

/// The 32 signed bytes at the front of `a`, as `load256` reads bytes.
#[target_feature(enable = "avx2")]
pub fn load256_i8(a: &[i8]) -> __m256i {
    let a = &a[..32];
    // SAFETY: `a` is 32 readable bytes, and the load has no alignment rule.
    unsafe { _mm256_loadu_si256(a.as_ptr().cast()) }
}

/// Eight f32 from the front of `x`.
#[target_feature(enable = "avx2")]
pub fn load_ps(x: &[f32]) -> __m256 {
    let x = &x[..8];
    // SAFETY: `x` is eight readable f32, and the load has no alignment rule.
    unsafe { _mm256_loadu_ps(x.as_ptr()) }
}

/// The sum of eight i32 lanes. Integer addition is exact, so the order is
/// free.
#[target_feature(enable = "avx2")]
pub fn hsum256(v: __m256i) -> i32 {
    let s = _mm_add_epi32(_mm256_castsi256_si128(v), _mm256_extracti128_si256::<1>(v));
    let s = _mm_add_epi32(s, _mm_shuffle_epi32::<0b01_00_11_10>(s));
    let s = _mm_add_epi32(s, _mm_shuffle_epi32::<0b10_11_00_01>(s));
    _mm_cvtsi128_si32(s)
}

/// Eight f32 lanes as an array, for the scalar pairwise step.
#[target_feature(enable = "avx2")]
pub fn lanes(v: __m256) -> [f32; 8] {
    let mut out = [0f32; 8];
    // SAFETY: `out` is eight writable f32, and the store has no alignment rule.
    unsafe { _mm256_storeu_ps(out.as_mut_ptr(), v) };
    out
}

/// The attention dot product on one 256-bit register: lane i holds sum
/// i mod 8, each step one fused multiply-add, as `fused::fma` rounds, so
/// the lanes equal the scalar sums bit for bit. AVX-512 machines run it too.
#[target_feature(enable = "avx2,fma")]
pub fn dot8(a: &[f32], b: &[f32]) -> f32 {
    let mut acc = _mm256_setzero_ps();
    let (ca, cb) = (a.chunks_exact(8), b.chunks_exact(8));
    let (ra, rb) = (ca.remainder(), cb.remainder());
    for (x, y) in ca.zip(cb) {
        acc = _mm256_fmadd_ps(load_ps(x), load_ps(y), acc);
    }
    let mut l = lanes(acc);
    for (i, (x, y)) in ra.iter().zip(rb).enumerate() {
        l[i] = super::fused::fma(*x, *y, l[i]);
    }
    super::fold::pairwise(l)
}

/// f16 widened eight at a time by F16C, whose conversion is exact, as the
/// scalar one is.
#[target_feature(enable = "avx2,f16c")]
pub fn widen(h: &[u16], out: &mut [f32]) {
    let n = out.len().min(h.len());
    let (mut hs, mut os) = (h[..n].chunks_exact(8), out[..n].chunks_exact_mut(8));
    for (h, o) in (&mut hs).zip(&mut os) {
        // SAFETY: `h` is eight readable u16 and `o` eight writable f32;
        // neither access has an alignment rule.
        unsafe {
            _mm256_storeu_ps(o.as_mut_ptr(), _mm256_cvtph_ps(_mm_loadu_si128(h.as_ptr().cast())))
        };
    }
    for (o, h) in os.into_remainder().iter_mut().zip(hs.remainder()) {
        *o = crate::quant::f16_to_f32(*h);
    }
}

/// How many blocks ahead `ahead` asks for. A decoding step reads every
/// weight once, and one thread does not keep enough loads in flight to
/// read at the memory rate on its own. Twenty-four blocks, measured
/// against twelve and thirty-six, cover the latency of this host memory,
/// rows running on into the next.
const AHEAD: usize = 24;

/// Asks for every cache line of the block `AHEAD` past the one at `w`, a
/// byte every 64 through it: the last line asked for reaches at least 63
/// bytes short of the end of the block, which the first line of the next block
/// covers. The weights of a row are so on their way from memory while this
/// block computes. A prefetch past the weights' end reads nothing it is
/// not given. Every x86-64 CPU has the prefetch instruction.
#[inline(always)]
pub(super) fn ahead(w: &[u8]) {
    for far in (AHEAD * w.len()..(AHEAD + 1) * w.len()).step_by(64) {
        // SAFETY: a prefetch is a hint: it neither faults nor reads into
        // the program, whatever the address; wrapping_add makes no claim
        // the address is in the slice.
        unsafe { _mm_prefetch::<_MM_HINT_T0>(w.as_ptr().wrapping_add(far).cast()) };
    }
}
