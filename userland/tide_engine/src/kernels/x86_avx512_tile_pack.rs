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
//! Sixteen Q4_K rows laid out for the AVX-512BW tile pass: each 4-value
//! step of a sub-block one 512-bit register, the four nibbles of row r (as
//! bytes) in its 32-bit lane r, beside the scales of each block, minimums and
//! multipliers, as `x86_avx2_tile_pack` lays out eight.

use super::x86_attend_sum::transpose;
use crate::quant::q4_k;
use alloc::vec::Vec;
use core::arch::x86_64::*;

/// One block of sixteen rows: steps, scales, minimums and multipliers,
/// row r in lane r (and lanes 2r, 2r + 1 of the i16 runs).
pub(super) struct Wide {
    pub(super) steps: [[u8; 64]; 64],
    pub(super) scales: [[i16; 32]; 8],
    pub(super) mins: [[i16; 32]; 4],
    pub(super) dw: [f32; 16],
    pub(super) mw: [f32; 16],
}

/// Rows `first..first + 16` of `w` (rows `row_bytes` apart), block by
/// block, laid out as `x86_avx2_tile_pack::eight` lays out eight.
#[target_feature(enable = "avx2")]
pub(super) fn sixteen(w: &[u8], row_bytes: usize, first: usize) -> Vec<Wide> {
    let blocks = row_bytes / q4_k::BLOCK;
    let mut out = Vec::with_capacity(blocks);
    for b in 0..blocks {
        let mut blk = Wide {
            steps: [[0; 64]; 64],
            scales: [[0; 32]; 8],
            mins: [[0; 32]; 4],
            dw: [0.0; 16],
            mw: [0.0; 16],
        };
        for r in 0..16 {
            let src = &w[(first + r) * row_bytes + q4_k::BLOCK * b..][..q4_k::BLOCK];
            let (sc, mn) = q4_k::scales_mins(&src[4..16]);
            (blk.dw[r], blk.mw[r]) = q4_k::multipliers(src);
            for (scales, v) in blk.scales.iter_mut().zip(sc) {
                scales[2 * r] = v as i16;
                scales[2 * r + 1] = v as i16;
            }
            for k in 0..4 {
                blk.mins[k][2 * r] = mn[2 * k] as i16;
                blk.mins[k][2 * r + 1] = mn[2 * k + 1] as i16;
            }
        }
        // Each half of a step is `x86_avx2_tile_pack::eight` transpose of
        // eight rows' runs, nibbles masked out.
        for c in 0..4 {
            for (h, half) in [0usize, 8].into_iter().enumerate() {
                let mut runs = [_mm256_setzero_si256(); 8];
                for (r, run) in runs.iter_mut().enumerate() {
                    let src = &w[(first + half + r) * row_bytes + q4_k::BLOCK * b..][..q4_k::BLOCK];
                    *run = super::x86::load256(&src[16 + 32 * c..]);
                }
                for nib in 0..2 {
                    let mut v = [_mm256_setzero_ps(); 8];
                    for (x, run) in v.iter_mut().zip(runs) {
                        let n = if nib == 0 { run } else { _mm256_srli_epi16::<4>(run) };
                        *x = _mm256_castsi256_ps(_mm256_and_si256(n, _mm256_set1_epi8(0x0f)));
                    }
                    for (t, step) in transpose(v).iter().enumerate() {
                        let at = blk.steps[8 * (2 * c + nib) + t][32 * h..].as_mut_ptr();
                        // SAFETY: half a step, 32 writable bytes; no alignment rule.
                        unsafe { _mm256_storeu_ps(at.cast(), *step) };
                    }
                }
            }
        }
        out.push(blk);
    }
    out
}
