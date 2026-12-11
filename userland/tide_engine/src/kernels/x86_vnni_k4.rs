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
//! Q4_K rows, sixteen at a time, against a packed batch on AVX-512 VNNI, scaled after
//! summing. The values of a row are nibbles (0..=15), unsigned bytes as they
//! are, so vpdpbusd sums a 32-value sub-block of a row against sixteen
//! activations at once, exactly; one multiply by the sub-block 6-bit
//! scale then adds it to the sum of the block. That is half the products the
//! hi and lo runs of the tile unit take (`x86_amx_split`), and the same
//! integers: the sum stands as the lo tile beside a zero hi tile, so the
//! AMX kernel fold (8 hi + lo) and store give the bits of every other class.

use super::batch::ActRow;
use super::tiles::TILE_ROWS as T;
use super::x86_amx_kfold::{fold_block, Facts};
use super::x86_amx_rows::Acc;
use super::x86_out::Out;
use super::x86_vnni_k4_narrow::sums_narrow;
use super::x86_vnni_k4_sums::sums;
use crate::quant::q4_k;
use alloc::vec;
use alloc::vec::Vec;
use core::arch::x86_64::*;

/// Whole tiles of sixteen rows (`w.len() / row_bytes` of them, as
/// `Kernels::rows` checked) against the packed batch. Each pair of
/// activation groups meets every tile in turn, so the pair is read from
/// memory once and from cache for the tiles after the first.
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vnni,avx2,f16c")]
pub(super) fn q4_k(w: &[u8], row_bytes: usize, acts: &[ActRow], packed: &[i8], mut out: Out) {
    let blocks = row_bytes / q4_k::BLOCK;
    let (len, rows) = (256 * blocks, w.len() / row_bytes);
    let mut q = vec![0u8; rows * len];
    let mut facts: Vec<Facts> = Vec::with_capacity(rows * blocks);
    for t in 0..rows / T {
        for b in 0..blocks {
            for r in T * t..T * (t + 1) {
                let blk = &w[r * row_bytes + q4_k::BLOCK * b..][..q4_k::BLOCK];
                super::x86_split_block::nibbles(blk, &mut q[r * len + 256 * b..]);
                facts.push((q4_k::scales_mins(&blk[4..16]), q4_k::multipliers(blk)));
            }
        }
    }
    for k in 0..acts.len().div_ceil(2 * T) {
        for t in 0..rows / T {
            let tile =
                (&q[T * t * len..T * (t + 1) * len], &facts[T * t * blocks..T * (t + 1) * blocks]);
            pair(tile, (len, blocks), acts, packed, k, (&mut out, t));
        }
    }
}

/// Tile `(q, facts)` against activation groups 2k and 2k + 1.
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vnni,avx2,f16c")]
fn pair(
    (q, facts): (&[u8], &[Facts]),
    (len, blocks): (usize, usize),
    acts: &[ActRow],
    packed: &[i8],
    k: usize,
    (out, t): (&mut Out, usize),
) {
    let zero = [0i32; T * T];
    let mut c = [[0i32; T * T]; 2];
    let groups: Vec<&[ActRow]> = acts.chunks(2 * T).nth(k).unwrap_or(&[]).chunks(T).collect();
    let mut acc: [Acc; 2] = [[_mm512_setzero_ps(); T]; 2];
    for (j, group) in groups.iter().enumerate() {
        out.warm((2 * k + j, group.len()), t);
    }
    for b in 0..blocks {
        let rows = &facts[T * b..T * (b + 1)];
        let p = |g: usize| &packed[T * ((2 * k + g) * len + 256 * b)..];
        match (groups.len(), super::declared::narrow()) {
            (2, false) => sums::<2>(q, len, rows, b, [p(0), p(1)], &mut c),
            (_, false) => sums::<1>(q, len, rows, b, [p(0)], &mut c),
            (2, true) => sums_narrow::<2>(q, len, rows, b, [p(0), p(1)], &mut c),
            (_, true) => sums_narrow::<1>(q, len, rows, b, [p(0)], &mut c),
        }
        for (j, group) in groups.iter().enumerate() {
            let quads = super::tiles_sums::quads(packed, acts.len(), len, 2 * k + j, b);
            fold_block(&mut acc[j], &zero, &c[j], rows, group, b, quads);
        }
    }
    for (j, group) in groups.iter().enumerate() {
        out.tile(&acc[j], (2 * k + j, group.len(), acts.len()), t);
    }
}
