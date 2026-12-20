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
//! Four Q6_K rows against one activation, the shape of a decoding step, as
//! `x86_wide_k::rows4` takes Q4_K: the four rows of a block share its
//! activation loads and one horizontal add tree, and fold in the lanes of
//! one register, each lane the operations of `fold::q6_k_step` in its
//! order, so every row has the bits of `q6_k_row`.

use super::super::x86::{ahead, load256};
use super::super::x86_wide_k::rows4::{sums4, widen4};
use super::super::x86_wide_k::{join, load512, load512_i8, scaled, tree};
use super::super::x86_wide_spread as spread;
use core::arch::x86_64::*;

/// The scaled products of one block of a row, before the -32 is taken
/// out, as two 256-bit halves added; and that -32 times the group sums.
#[target_feature(enable = "avx512f,avx512bw,avx2,f16c")]
fn block(w: &[u8], acts: &[__m512i; 4], bsums: &[i16]) -> (__m256i, i32) {
    ahead(w);
    // SAFETY: `w[192..208]` is sixteen readable bytes; no alignment rule.
    let sixteen = unsafe { _mm_loadu_si128(w[192..208].as_ptr().cast()) };
    let scales = _mm512_castsi256_si512(_mm256_cvtepi8_epi16(sixteen));
    let (lo4, two) = (_mm512_set1_epi8(0x0f), _mm512_set1_epi8(0x03));
    let mut out = [_mm512_setzero_si512(); 4];
    for h in 0..2 {
        let ql = load512(&w[64 * h..]);
        let qh = load256(&w[128 + 32 * h..]);
        let qh = join(qh, _mm256_srli_epi16::<2>(qh));
        let steps = [(ql, qh), (_mm512_srli_epi16::<4>(ql), _mm512_srli_epi16::<4>(qh))];
        for (p, (low, high)) in steps.into_iter().enumerate() {
            let high = _mm512_slli_epi16::<4>(_mm512_and_si512(high, two));
            let q = _mm512_or_si512(_mm512_and_si512(low, lo4), high);
            let c = 2 * h + p;
            out[c] = scaled(q, acts[c], spread::q6_k(scales, c));
        }
    }
    let offset: i32 = (0..16).map(|g| i32::from(w[192 + g] as i8) * i32::from(bsums[g])).sum();
    let t = tree(out);
    (_mm256_add_epi32(_mm512_castsi512_si256(t), _mm512_extracti64x4_epi64::<1>(t)), 32 * offset)
}

/// Rows `w[r * row_bytes..]`, r < 4, against the activation `d`, `qs`,
/// `bsums`, into `out[..4]`.
#[target_feature(enable = "avx512f,avx512bw,avx2,f16c")]
pub(in super::super) fn q6_k_rows4(
    w: &[u8],
    row_bytes: usize,
    d: &[f32],
    qs: &[i8],
    bsums: &[i16],
    out: &mut [f32],
) {
    let blocks = d.len().min(row_bytes / 210).min(qs.len() / 256).min(bsums.len() / 16);
    let mut acc = _mm_setzero_ps();
    for b in 0..blocks {
        let a = &qs[256 * b..256 * b + 256];
        let acts: [__m512i; 4] = core::array::from_fn(|c| load512_i8(&a[64 * c..]));
        let s = &bsums[16 * b..16 * b + 16];
        let mut is = [_mm256_setzero_si256(); 4];
        let (mut off, mut dw) = ([0i32; 4], [0u16; 4]);
        for r in 0..4 {
            let blk = &w[r * row_bytes + 210 * b..][..210];
            (is[r], off[r]) = block(blk, &acts, s);
            dw[r] = u16::from_le_bytes([blk[208], blk[209]]);
        }
        // SAFETY: `off` is four readable i32; no alignment rule.
        let off = unsafe { _mm_loadu_si128(off.as_ptr().cast()) };
        let isum = _mm_sub_epi32(sums4(is), off);
        let term = _mm_mul_ps(_mm_mul_ps(widen4(dw), _mm_set1_ps(d[b])), _mm_cvtepi32_ps(isum));
        acc = _mm_add_ps(acc, term);
    }
    let out = &mut out[..4];
    // SAFETY: `out` is four writable f32, as the 128-bit store writes, and
    // the store has no alignment rule.
    unsafe { _mm_storeu_ps(out.as_mut_ptr(), acc) };
}
