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
//! Sixteen Q6_K rows against a packed batch on AVX-512 VNNI: the AMX
//! the split runs of kernel (`x86_amx_q6`), summed by vpdpbusd
//! (`x86_vnni_tile`), then its fold. The lo run (0..=63) is an unsigned
//! byte as it is; the hi run (-64..=62) is not, so it is met as hi + 64
//! (0..=126), and 64 times the sum of each activation over the block, the sum
//! of its sixteen group sums, is taken back out of the sum of every row. Every
//! step is exact in i32, so the hi tile is the one the tile unit forms.

use super::batch::ActRow;
use super::tiles::TILE_ROWS as T;
use super::x86_amx_q6::{fold, split};
use super::x86_amx_rows::{store, Acc};
use super::x86_vnni_tile::hi_lo;
use crate::quant::q6_k;
use alloc::vec::Vec;
use core::arch::x86_64::*;

/// Takes 64 times the block sum of each activation out of the hi sums of every row.
fn unbias(hi: &mut [i32; T * T], group: &[ActRow], b: usize) {
    let sums: [i32; T] = core::array::from_fn(|n| {
        group.get(n).map_or(0, |a| a.bsums[16 * b..16 * b + 16].iter().map(|s| *s as i32).sum())
    });
    for row in hi.chunks_exact_mut(T) {
        for (v, s) in row.iter_mut().zip(sums) {
            *v -= 64 * s;
        }
    }
}

#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vnni,avx2,f16c")]
pub(super) fn q6_k(w: &[u8], row_bytes: usize, acts: &[ActRow], packed: &[i8], out: &mut [f32]) {
    let blocks = row_bytes / q6_k::BLOCK;
    let len = 256 * blocks;
    let (hi, lo, dw) = split(w, row_bytes);
    let hi: Vec<i8> = hi.iter().map(|v| v + 64).collect();
    let mut c = [[0i32; T * T]; 4];
    for (k, pair) in acts.chunks(2 * T).enumerate() {
        let groups: Vec<&[ActRow]> = pair.chunks(T).collect();
        let mut acc: [Acc; 2] = [[_mm512_setzero_ps(); T]; 2];
        for b in 0..blocks {
            let at = 256 * b;
            let p = |g: usize| &packed[T * ((2 * k + g) * len + at)..];
            if groups.len() == 2 {
                hi_lo::<2>((&hi, &lo), len, at, [p(0), p(1)], &mut c);
            } else {
                hi_lo::<1>((&hi, &lo), len, at, [p(0)], &mut c);
            }
            for (j, group) in groups.iter().enumerate() {
                unbias(&mut c[2 * j], group, b);
                fold(&mut acc[j], (&c[2 * j], &c[2 * j + 1]), &dw[T * b..T * (b + 1)], group, b);
            }
        }
        for (j, group) in groups.iter().enumerate() {
            store(&acc[j], 2 * k + j, group.len(), acts.len(), out);
        }
    }
}
