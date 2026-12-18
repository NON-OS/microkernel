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

//! AVX2 Q4_K rows, eight blocks at a time. Each block leaves its sums in
//! lanes and eight blocks meet in one `sum8`: summed across its lanes one
//! by one, a block took two horizontal sums, about a sixth of its work,
//! and decode read Q4_K at 53% to 73% of memory on avx2 against 80% and
//! more on the wider classes. Each term is formed in lanes as
//! `fold::q4_k_step` forms it and the terms are added in block order, so
//! the bits are those of one block at a time.

use super::super::fold::q4_k_step;
use super::super::x86::{ahead, lanes, load_ps};
use super::super::x86_avx2_blocks::{q4_k_isums, q4_k_lanes, sum8};
use core::arch::x86_64::*;

/// The dot product of one Q4_K row with a quantized activation.
#[target_feature(enable = "avx2,f16c")]
pub(in super::super) fn q4_k_row8(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
    let blocks = d.len().min(row.len() / 144).min(qs.len() / 256).min(bsums.len() / 16);
    let mut acc = 0f32;
    for g in 0..blocks / 8 {
        let (mut dw, mut mw) = ([0u16; 8], [0u16; 8]);
        let mut sums = [[_mm256_setzero_si256(); 8]; 2];
        for j in 0..8 {
            let b = 8 * g + j;
            let w = &row[144 * b..144 * b + 144];
            ahead(w);
            (dw[j], mw[j]) = (u16::from_le_bytes([w[0], w[1]]), u16::from_le_bytes([w[2], w[3]]));
            (sums[0][j], sums[1][j]) = q4_k_lanes(w, &qs[256 * b..], &bsums[16 * b..]);
        }
        // SAFETY: `dw` and `mw` are eight readable u16 each, and the loads
        // have no alignment rule.
        let (dw, mw) = unsafe {
            let load = |h: &[u16; 8]| _mm_loadu_si128(h.as_ptr().cast());
            (_mm256_cvtph_ps(load(&dw)), _mm256_cvtph_ps(load(&mw)))
        };
        let da = load_ps(&d[8 * g..]);
        let term = |m: __m256, s: [__m256i; 8]| {
            _mm256_mul_ps(_mm256_mul_ps(m, da), _mm256_cvtepi32_ps(sum8(s)))
        };
        let (plus, minus) = (term(dw, sums[0]), term(mw, sums[1]));
        for (p, m) in lanes(plus).into_iter().zip(lanes(minus)) {
            acc += p;
            acc -= m;
        }
    }
    for b in blocks / 8 * 8..blocks {
        let w = &row[144 * b..144 * b + 144];
        ahead(w);
        let (isum, imin) = q4_k_isums(w, &qs[256 * b..], &bsums[16 * b..]);
        let (dw, mw) = super::super::x86_f16::q4_k_multipliers(w);
        q4_k_step(&mut acc, isum, imin, dw, mw, d[b]);
    }
    acc
}
