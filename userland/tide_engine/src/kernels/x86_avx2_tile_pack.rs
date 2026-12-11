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
//! Eight Q4_K rows laid out for the tile pass of AVX2: each 4-value step of a
//! sub-block is one 256-bit register, the four nibbles of row r (as bytes) in
//! its 32-bit lane r, so one vpmaddubsw meets eight rows with one
//! the four values of the activation broadcast. Beside them, per block: each
//! sub-block scales and each pair of sub-blocks' minimums as i16, row r
//! in lanes 2r and 2r + 1, and the rows' two multipliers.

use super::x86_attend_sum::transpose;
use crate::quant::q4_k;
use alloc::vec::Vec;
use core::arch::x86_64::*;

/// Rows a register holds, one per 32-bit lane.
pub(super) const ROWS: usize = 8;

/// One block of eight rows: 64 steps of 32 bytes, eight sub-blocks'
/// scales, four pairs of minimums, then the multipliers.
pub(super) struct Block {
    pub(super) steps: [[u8; 32]; 64],
    pub(super) scales: [[i16; 16]; 8],
    pub(super) mins: [[i16; 16]; 4],
    pub(super) dw: [f32; ROWS],
    pub(super) mw: [f32; ROWS],
}

/// Rows `first..first + 8` of `w` (rows `row_bytes` apart), block by block.
/// A sub-block steps are its rows' 32-byte runs, nibbles masked out,
/// turned by an 8 x 8 transpose of 32-bit words: the lane r of step t is row
/// the word of the r t. The shuffles move bits and nothing else.
#[target_feature(enable = "avx2")]
pub(super) fn eight(w: &[u8], row_bytes: usize, first: usize) -> Vec<Block> {
    let blocks = row_bytes / q4_k::BLOCK;
    let mut out = Vec::with_capacity(blocks);
    let low = _mm256_set1_epi8(0x0f);
    for b in 0..blocks {
        let mut blk = Block {
            steps: [[0; 32]; 64],
            scales: [[0; 16]; 8],
            mins: [[0; 16]; 4],
            dw: [0.0; ROWS],
            mw: [0.0; ROWS],
        };
        let src = |r: usize| &w[(first + r) * row_bytes + q4_k::BLOCK * b..][..q4_k::BLOCK];
        for r in 0..ROWS {
            let (sc, mn) = q4_k::scales_mins(&src(r)[4..16]);
            (blk.dw[r], blk.mw[r]) = q4_k::multipliers(src(r));
            for (scales, v) in blk.scales.iter_mut().zip(sc) {
                scales[2 * r] = v as i16;
                scales[2 * r + 1] = v as i16;
            }
            for k in 0..4 {
                blk.mins[k][2 * r] = mn[2 * k] as i16;
                blk.mins[k][2 * r + 1] = mn[2 * k + 1] as i16;
            }
        }
        // Sub-block s is run s / 2 low nibbles (s even) or high ones.
        for c in 0..4 {
            let mut runs = [_mm256_setzero_si256(); ROWS];
            for (r, run) in runs.iter_mut().enumerate() {
                *run = super::x86::load256(&src(r)[16 + 32 * c..]);
            }
            for half in 0..2 {
                let mut v = [_mm256_setzero_ps(); ROWS];
                for (x, run) in v.iter_mut().zip(runs) {
                    let n = if half == 0 { run } else { _mm256_srli_epi16::<4>(run) };
                    *x = _mm256_castsi256_ps(_mm256_and_si256(n, low));
                }
                for (t, step) in transpose(v).iter().enumerate() {
                    // SAFETY: a step is 32 writable bytes; no alignment rule.
                    unsafe {
                        _mm256_storeu_ps(
                            blk.steps[8 * (2 * c + half) + t].as_mut_ptr().cast(),
                            *step,
                        )
                    };
                }
            }
        }
        out.push(blk);
    }
    out
}
