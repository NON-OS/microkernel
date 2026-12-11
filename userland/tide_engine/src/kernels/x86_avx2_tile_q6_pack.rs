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
//! The weights of the Q6_K tile pass of AVX2: eight rows of a block packed a
//! step to a register, their scales laid out for vpmaddwd.

use crate::quant::q6_k;
use alloc::vec::Vec;

pub(super) const ROWS: usize = 8;

pub(super) struct Block {
    pub(super) steps: [[u8; 32]; 64],
    /// The scale of Group g, row r in lanes 2r and 2r + 1.
    pub(super) scales: [[i16; 16]; 16],
    /// Groups 2k and 2k + 1 scales, the pair of row r in lanes 2r, 2r + 1.
    pub(super) pairs: [[i16; 16]; 8],
    pub(super) dw: [f32; ROWS],
}

pub(super) fn eight(w: &[u8], row_bytes: usize, first: usize) -> Vec<Block> {
    (0..row_bytes / q6_k::BLOCK)
        .map(|b| {
            let mut blk = Block {
                steps: [[0; 32]; 64],
                scales: [[0; 16]; 16],
                pairs: [[0; 16]; 8],
                dw: [0.0; ROWS],
            };
            for r in 0..ROWS {
                let src = &w[(first + r) * row_bytes + q6_k::BLOCK * b..][..q6_k::BLOCK];
                for (v, q) in q6_k::unpack(src).iter().enumerate() {
                    blk.steps[v / 4][4 * r + v % 4] = (q + 32) as u8;
                }
                for g in 0..16 {
                    let sc = src[192 + g] as i8 as i16;
                    blk.scales[g][2 * r] = sc;
                    blk.scales[g][2 * r + 1] = sc;
                    blk.pairs[g / 2][2 * r + g % 2] = sc;
                }
                blk.dw[r] = q6_k::multiplier(src);
            }
            blk
        })
        .collect()
}
