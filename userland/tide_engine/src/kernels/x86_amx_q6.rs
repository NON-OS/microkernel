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
//! Q6_K sixteen rows against a packed batch, each block scaled sums
//! whole in the tile unit. A value (-32..=31) times its sub-block signed
//! scale is p in -4096..=3968, which is 64 hi + lo with hi = p >> 6 in
//! -64..=62 and lo = p & 63 in 0..=63, both signed bytes: the hi and lo
//! runs are multiplied in two sum tiles 64 values a product (`Tiles::
//! hi_lo`, two groups at once with `hi_lo2`), and the sum of a block is 64 times
//! the one plus the other, exactly in i32, folded as `fold::q6_k_step`.

use super::batch::ActRow;
use super::tiles::TILE_ROWS as T;
use super::x86_amx_pair::Pair;
use super::x86_amx_rows::{per_act, plus, Acc};
use super::x86_amx_split::HiLo;
use super::x86_amx_tile::Tiles;
use super::x86_out::Out;
use crate::quant::q6_k;
use alloc::vec;
use alloc::vec::Vec;
use core::arch::x86_64::*;

/// Sixteen rows' scaled values as hi and lo runs, 256 bytes a block each,
/// row-major, and the row multipliers of each block, block-major.
pub(super) fn split(w: &[u8], row_bytes: usize) -> (Vec<i8>, Vec<i8>, Vec<f32>) {
    let blocks = row_bytes / q6_k::BLOCK;
    let (mut hi, mut lo) = (vec![0i8; T * 256 * blocks], vec![0i8; T * 256 * blocks]);
    let mut dw = vec![0f32; T * blocks];
    for m in 0..T {
        for b in 0..blocks {
            let blk = &w[m * row_bytes + q6_k::BLOCK * b..][..q6_k::BLOCK];
            let at = m * 256 * blocks + 256 * b;
            for (j, v) in q6_k::unpack(blk).iter().enumerate() {
                let p = *v as i32 * blk[192 + j / 16] as i8 as i32;
                hi[at + j] = (p >> 6) as i8;
                lo[at + j] = (p & 63) as i8;
            }
            dw[T * b + m] = q6_k::multiplier(blk);
        }
    }
    (hi, lo, dw)
}

/// Adds block `b` of `group` into `acc` from its hi and lo sum tiles.
#[target_feature(enable = "avx512f,avx512bw,avx512vl")]
pub(super) fn fold(
    acc: &mut Acc,
    c: (&[i32; 256], &[i32; 256]),
    dw: &[f32],
    group: &[ActRow],
    b: usize,
) {
    let da = per_act(group, |a| a.d[b]);
    for (m, row) in acc.iter_mut().enumerate() {
        // SAFETY: m < 16 and each sum tile is 256 i32, so the sixteen
        // from 16 m are inside it; the loads have no alignment rule.
        let (h, l) = unsafe {
            let at = |t: &[i32; 256]| _mm512_loadu_si512(t[T * m..].as_ptr().cast());
            (at(c.0), at(c.1))
        };
        let isum = _mm512_add_epi32(_mm512_slli_epi32::<6>(h), l);
        *row = plus(*row, isum, dw[m], da);
    }
}

/// # Safety
/// As `x86_amx_rows::q8_0`.
#[target_feature(enable = "avx512f,avx512bw,avx512vl")]
pub(super) unsafe fn q6_k(
    w: &[u8],
    row_bytes: usize,
    acts: &[ActRow],
    packed: &[i8],
    mut out: Out,
) {
    let blocks = row_bytes / q6_k::BLOCK;
    let len = 256 * blocks;
    let (hi, lo, dw) = split(w, row_bytes);
    // SAFETY: the contract of the caller gives what `begin` asks: AMX-TILE and
    // AMX-INT8 present and the tile state granted to this process.
    let tiles = unsafe { Tiles::begin(64) };
    let groups: Vec<&[ActRow]> = acts.chunks(T).collect();
    let (mut c2, mut c4): (HiLo, Pair) = ([[0; T * T]; 2], [[0; T * T]; 4]);
    for (k, pair) in groups.chunks(2).enumerate() {
        let mut acc: [Acc; 2] = [[_mm512_setzero_ps(); T]; 2];
        pair.iter().enumerate().for_each(|(j, g)| out.warm((2 * k + j, g.len()), 0));
        for b in 0..blocks {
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
            let rows = &dw[T * b..T * (b + 1)];
            for (j, group) in pair.iter().enumerate() {
                let c =
                    if pair.len() == 2 { (&c4[2 * j], &c4[2 * j + 1]) } else { (&c2[0], &c2[1]) };
                fold(&mut acc[j], c, rows, group, b);
            }
        }
        for (j, group) in pair.iter().enumerate() {
            out.tile(&acc[j], (2 * k + j, group.len(), acts.len()), 0);
        }
    }
}
