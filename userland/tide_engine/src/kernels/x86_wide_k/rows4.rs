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
//! Four Q4_K rows against one activation, the shape of a decoding step. A
//! row at a time loads the activation of each block again for every row,
//! and pays a 512-bit reduce, a horizontal sum and a scalar fold for each
//! row and block. Here the four rows of a block share its activation
//! loads, their sums meet in one horizontal add tree, and the four folds
//! run in the lanes of one register, each lane the operations of
//! `fold::q4_k_step` in its order, so every row has the bits of `q4_k_row`.

use super::super::x86::ahead;
use super::super::x86_wide_spread as spread;
use super::{load256, load512_i8, scaled, tree};
use crate::quant::q4_k;
use core::arch::x86_64::*;

/// The full sum of each of four registers, in the lanes of one.
#[target_feature(enable = "avx512f,avx512bw,avx2,f16c")]
pub(in crate::kernels) fn sums4(v: [__m256i; 4]) -> __m128i {
    let h = _mm256_hadd_epi32(_mm256_hadd_epi32(v[0], v[1]), _mm256_hadd_epi32(v[2], v[3]));
    _mm_add_epi32(_mm256_castsi256_si128(h), _mm256_extracti128_si256::<1>(h))
}

/// Four f16 multipliers widened, exactly.
#[target_feature(enable = "avx512f,avx512bw,avx2,f16c")]
pub(in crate::kernels) fn widen4(h: [u16; 4]) -> __m128 {
    let bits =
        u64::from(h[0]) | u64::from(h[1]) << 16 | u64::from(h[2]) << 32 | u64::from(h[3]) << 48;
    _mm_cvtph_ps(_mm_cvtsi64_si128(bits as i64))
}

/// Rows `w[r * row_bytes..]`, r < 4, against the activation `d`, `qs`,
/// `bsums`, into `out[..4]`.
#[target_feature(enable = "avx512f,avx512bw,avx2,f16c")]
pub(in super::super) fn q4_k_rows4(
    w: &[u8],
    row_bytes: usize,
    d: &[f32],
    qs: &[i8],
    bsums: &[i16],
    out: &mut [f32],
) {
    let blocks = d.len().min(row_bytes / 144).min(qs.len() / 256).min(bsums.len() / 16);
    let mask = _mm512_set1_epi8(0x0f);
    let mut acc = _mm_setzero_ps();
    for b in 0..blocks {
        let a = &qs[256 * b..256 * b + 256];
        let acts: [__m512i; 4] = core::array::from_fn(|c| load512_i8(&a[64 * c..]));
        // SAFETY: sixteen readable i16 at `16 b`, as the 256-bit load
        // reads, and the load has no alignment rule.
        let sums = unsafe { _mm256_loadu_si256(bsums[16 * b..16 * b + 16].as_ptr().cast()) };
        let (mut is, mut im) = ([_mm256_setzero_si256(); 4], [_mm256_setzero_si256(); 4]);
        let (mut dw, mut mw) = ([0u16; 4], [0u16; 4]);
        for r in 0..4 {
            let blk = &w[r * row_bytes + 144 * b..][..144];
            ahead(blk);
            dw[r] = u16::from_le_bytes([blk[0], blk[1]]);
            mw[r] = u16::from_le_bytes([blk[2], blk[3]]);
            let (sc, mn) = q4_k::scales_mins(&blk[4..16]);
            let eight = _mm_cvtsi64_si128(i64::from_le_bytes(sc));
            let scales = _mm512_castsi128_si512(_mm_cvtepu8_epi16(eight));
            let steps: [__m512i; 4] = core::array::from_fn(|c| {
                let run = _mm512_broadcast_i64x4(load256(&blk[16 + 32 * c..]));
                let q = _mm512_and_si512(_mm512_mask_srli_epi16::<4>(run, 0xffff_0000, run), mask);
                scaled(q, acts[c], spread::q4_k(scales, c))
            });
            let t = tree(steps);
            is[r] = _mm256_add_epi32(_mm512_castsi512_si256(t), _mm512_extracti64x4_epi64::<1>(t));
            let mins = _mm_cvtsi64_si128(i64::from_le_bytes(mn));
            im[r] = _mm256_madd_epi16(sums, _mm256_cvtepu8_epi16(_mm_unpacklo_epi8(mins, mins)));
        }
        let da = _mm_set1_ps(d[b]);
        let plus = _mm_mul_ps(_mm_mul_ps(widen4(dw), da), _mm_cvtepi32_ps(sums4(is)));
        acc = _mm_add_ps(acc, plus);
        let minus = _mm_mul_ps(_mm_mul_ps(widen4(mw), da), _mm_cvtepi32_ps(sums4(im)));
        acc = _mm_sub_ps(acc, minus);
    }
    let out = &mut out[..4];
    // SAFETY: `out` is four writable f32, as the 128-bit store writes, and
    // the store has no alignment rule.
    unsafe { _mm_storeu_ps(out.as_mut_ptr(), acc) };
}
