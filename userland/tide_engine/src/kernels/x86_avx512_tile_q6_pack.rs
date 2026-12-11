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
//! Weight rows for timing kernels: bytes that read as blocks of a format,
//! The weights of the AVX-512BW Q6_K tile pass: sixteen rows of a block, the
//! first eight as `x86_avx2_tile_q6_pack` lays them in the low 32 bytes
//! of a step and the next eight in the high 32, so row r is in 32-bit
//! lane r of a zmm step, and each run of scales and pairs likewise, row r in
//! i16 lanes 2r and 2r + 1.

use super::super::x86_attend_sum::transpose;
use super::super::x86_avx2_tile_q6_pack::unpacked;
use crate::quant::q6_k;
use alloc::vec::Vec;
use core::arch::x86_64::*;

pub(super) const ROWS: usize = 16;

pub(super) struct Wide {
    pub(super) steps: [[u8; 64]; 64],
    /// The scale of group g, row r in lanes 2r and 2r + 1.
    pub(super) scales: [[i16; 32]; 16],
    /// The scales of groups 2k and 2k + 1, the pair of row r in lanes 2r
    /// and 2r + 1.
    pub(super) pairs: [[i16; 32]; 8],
    pub(super) dw: [f32; ROWS],
}

/// Rows `first..first + 16` of `w` (rows `row_bytes` apart), block by
/// block: each eight rows unpacked and transposed as the AVX2 pack does,
/// into the low or the high 32 bytes of each step.
#[target_feature(enable = "avx2")]
pub(super) fn sixteen(w: &[u8], row_bytes: usize, first: usize) -> Vec<Wide> {
    let blocks = row_bytes / q6_k::BLOCK;
    let mut out = Vec::with_capacity(blocks);
    for b in 0..blocks {
        let mut blk = Wide {
            steps: [[0; 64]; 64],
            scales: [[0; 32]; 16],
            pairs: [[0; 32]; 8],
            dw: [0.0; 16],
        };
        for half in 0..2 {
            let mut runs = [[_mm256_setzero_si256(); 8]; 8];
            for (r8, run) in runs.iter_mut().enumerate() {
                let r = 8 * half + r8;
                let src = &w[(first + r) * row_bytes + q6_k::BLOCK * b..][..q6_k::BLOCK];
                *run = unpacked(src);
                for g in 0..16 {
                    let sc = src[192 + g] as i8 as i16;
                    blk.scales[g][2 * r] = sc;
                    blk.scales[g][2 * r + 1] = sc;
                    blk.pairs[g / 2][2 * r + g % 2] = sc;
                }
                blk.dw[r] = q6_k::multiplier(src);
            }
            for k in 0..8 {
                let mut v = [_mm256_setzero_ps(); 8];
                for (x, run) in v.iter_mut().zip(&runs) {
                    *x = _mm256_castsi256_ps(run[k]);
                }
                for (t, step) in transpose(v).iter().enumerate() {
                    let at = blk.steps[8 * k + t][32 * half..].as_mut_ptr();
                    // SAFETY: half a step, 32 writable bytes; no alignment rule.
                    unsafe { _mm256_storeu_ps(at.cast(), *step) };
                }
            }
        }
        out.push(blk);
    }
    out
}
