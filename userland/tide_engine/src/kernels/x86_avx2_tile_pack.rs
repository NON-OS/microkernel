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

use crate::quant::q4_k;
use alloc::vec::Vec;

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
pub(super) fn eight(w: &[u8], row_bytes: usize, first: usize) -> Vec<Block> {
    let blocks = row_bytes / q4_k::BLOCK;
    let mut out = Vec::with_capacity(blocks);
    for b in 0..blocks {
        let mut blk = Block {
            steps: [[0; 32]; 64],
            scales: [[0; 16]; 8],
            mins: [[0; 16]; 4],
            dw: [0.0; ROWS],
            mw: [0.0; ROWS],
        };
        for r in 0..ROWS {
            let src = &w[(first + r) * row_bytes + q4_k::BLOCK * b..][..q4_k::BLOCK];
            let (sc, mn) = q4_k::scales_mins(&src[4..16]);
            (blk.dw[r], blk.mw[r]) = q4_k::multipliers(src);
            // Sub-block s is run s / 2 low nibbles (s even) or high ones.
            for s in 0..8 {
                let run = &src[16 + 32 * (s / 2)..][..32];
                let shift = 4 * (s % 2);
                for t in 0..8 {
                    for v in 0..4 {
                        blk.steps[8 * s + t][4 * r + v] = (run[4 * t + v] >> shift) & 0x0f;
                    }
                }
                blk.scales[s][2 * r] = sc[s] as i16;
                blk.scales[s][2 * r + 1] = sc[s] as i16;
            }
            for k in 0..4 {
                blk.mins[k][2 * r] = mn[2 * k] as i16;
                blk.mins[k][2 * r + 1] = mn[2 * k + 1] as i16;
            }
        }
        out.push(blk);
    }
    out
}
