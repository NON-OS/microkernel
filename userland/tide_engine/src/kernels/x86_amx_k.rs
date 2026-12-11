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
//! Q4_K sixteen rows against a packed batch. Each task splits its rows'
//! values once into hi and lo runs (`x86_amx_split`) and reads each row
//! scales once, both then serving every group of sixteen activations; a
//! the sums of the block are exact in i32, and each block folds as `fold::q4_k_step`
//! (`x86_amx_kfold`), so the bits are the row kernels'.

use super::batch::ActRow;
use super::tiles::TILE_ROWS as T;
use super::x86_amx_kfold::fold_block;
use super::x86_amx_pair::Pair;
use super::x86_amx_rows::Acc;
use super::x86_amx_split::{split, HiLo};
use super::x86_amx_tile::Tiles;
use super::x86_out::Out;
use crate::quant::q4_k;
use alloc::vec::Vec;
use core::arch::x86_64::*;

/// # Safety
/// As `x86_amx_rows::q8_0`.
#[target_feature(enable = "avx512f,avx512bw,avx512vl")]
pub(super) unsafe fn q4_k(
    w: &[u8],
    row_bytes: usize,
    acts: &[ActRow],
    packed: &[i8],
    mut out: Out,
) {
    let blocks = row_bytes / q4_k::BLOCK;
    let len = 256 * blocks;
    let (hi, lo) = split(w, row_bytes);
    let facts: Vec<_> = (0..blocks)
        .flat_map(|b| (0..T).map(move |m| (m, b)))
        .map(|(m, b)| {
            let blk = &w[m * row_bytes + q4_k::BLOCK * b..][..q4_k::BLOCK];
            (q4_k::scales_mins(&blk[4..16]), q4_k::multipliers(blk))
        })
        .collect();
    // SAFETY: the contract of the caller gives what `begin` asks: AMX-TILE and
    // AMX-INT8 present and the tile state granted to this process.
    let tiles = unsafe { Tiles::begin(64) };
    let groups: Vec<&[ActRow]> = acts.chunks(T).collect();
    let (mut c2, mut c4): (HiLo, Pair) = ([[0; T * T]; 2], [[0; T * T]; 4]);
    for (k, pair) in groups.chunks(2).enumerate() {
        let mut acc: [Acc; 2] = [[_mm512_setzero_ps(); T]; 2];
        pair.iter().enumerate().for_each(|(j, g)| out.warm((2 * k + j, g.len()), 0));
        for b in 0..blocks {
            let rows = &facts[T * b..T * (b + 1)];
            let at = 256 * b;
            // SAFETY: sixteen rows of `len` split values, 256 from `at`;
            // the values of each group at..at + 256 are 4096 packed bytes.
            unsafe {
                let (h, l) = (hi.as_ptr().add(at), lo.as_ptr().add(at));
                let p0 = packed.as_ptr().add(T * (2 * k * len + at));
                if pair.len() == 2 {
                    let p1 = packed.as_ptr().add(T * ((2 * k + 1) * len + at));
                    tiles.hi_lo2(h, l, len, p0, p1, &mut c4);
                } else {
                    tiles.hi_lo(h, l, len, p0, &mut c2);
                }
            }
            for (j, group) in pair.iter().enumerate() {
                let (h, l) =
                    if pair.len() == 2 { (&c4[2 * j], &c4[2 * j + 1]) } else { (&c2[0], &c2[1]) };
                let quads = super::tiles_sums::quads(packed, acts.len(), len, 2 * k + j, b);
                fold_block(&mut acc[j], h, l, rows, group, b, quads);
            }
        }
        for (j, group) in pair.iter().enumerate() {
            out.tile(&acc[j], (2 * k + j, group.len(), acts.len()), 0);
        }
    }
}
