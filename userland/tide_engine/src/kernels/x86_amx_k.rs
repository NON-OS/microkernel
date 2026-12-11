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
//! The K-quants' sixteen rows against a packed batch. Their values are
//! unpacked to signed bytes once per task, and the scales of each row read once
//! per task, both then serving every group of sixteen activations. A
//! sub-block tile sums are scaled per row in integers, exactly, and each
//! block folds as `x86_amx_rows` folds, so the bits are the row kernels'.

use super::batch::ActRow;
use super::tiles::TILE_ROWS as T;
use super::x86_amx_kfold::fold_block;
use super::x86_amx_pair::Pair;
use super::x86_amx_rows::{store, Acc};
use super::x86_amx_split::{split, HiLo};
use super::x86_amx_tile::Tiles;
use crate::quant::q4_k;
use alloc::vec;
use alloc::vec::Vec;
use core::arch::x86_64::*;

/// Sixteen rows' values as signed bytes, 256 per block, and each block
/// row facts (`read`), block-major: `facts[T b + m]`.
pub(super) fn unpacked<F>(
    w: &[u8],
    row_bytes: usize,
    block: usize,
    unpack: impl Fn(&[u8], &mut [i8]),
    read: impl Fn(&[u8]) -> F,
) -> (Vec<i8>, Vec<F>) {
    let blocks = row_bytes / block;
    let mut q = vec![0i8; T * 256 * blocks];
    let mut facts = Vec::with_capacity(T * blocks);
    for b in 0..blocks {
        for m in 0..T {
            let blk = &w[m * row_bytes + block * b..m * row_bytes + block * (b + 1)];
            unpack(blk, &mut q[m * 256 * blocks + 256 * b..][..256]);
            facts.push(read(blk));
        }
    }
    (q, facts)
}

/// # Safety
/// As `x86_amx_rows::q8_0`.
#[target_feature(enable = "avx512f,avx512bw,avx512vl")]
pub(super) unsafe fn q4_k(
    w: &[u8],
    row_bytes: usize,
    acts: &[ActRow],
    packed: &[i8],
    out: &mut [f32],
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
    // SAFETY: the contract of the caller.
    let tiles = unsafe { Tiles::begin(64) };
    let groups: Vec<&[ActRow]> = acts.chunks(T).collect();
    let (mut c2, mut c4): (HiLo, Pair) = ([[0; T * T]; 2], [[0; T * T]; 4]);
    for (k, pair) in groups.chunks(2).enumerate() {
        let mut acc: [Acc; 2] = [[_mm512_setzero_ps(); T]; 2];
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
                fold_block(&mut acc[j], h, l, rows, group, b);
            }
        }
        for (j, group) in pair.iter().enumerate() {
            store(&acc[j], 2 * k + j, group.len(), acts.len(), out);
        }
    }
}
