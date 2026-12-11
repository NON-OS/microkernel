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
//! Sixteen Q6_K rows against a packed batch on AVX-512 VNNI. The rows'
//! values plus 32 are summed a 16-value sub-block at a time and scaled
//! after (`x86_vnni_q6_sums`), half the products of the tile unit split
//! runs, exactly the same integers: the sum stands as the lo tile beside a
//! zero hi tile, so the AMX kernel fold (64 hi + lo) and store give
//! the bits of every other class.

use super::batch::ActRow;
use super::tiles::TILE_ROWS as T;
use super::tiles_sums::pairs;
use super::x86_amx_q6::fold;
use super::x86_amx_rows::{store, Acc};
use super::x86_vnni_q6_sums::sums;
use crate::quant::q6_k;
use alloc::vec;
use alloc::vec::Vec;
use core::arch::x86_64::*;

#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vnni,avx2,f16c")]
pub(super) fn q6_k(w: &[u8], row_bytes: usize, acts: &[ActRow], packed: &[i8], out: &mut [f32]) {
    let blocks = row_bytes / q6_k::BLOCK;
    let len = 256 * blocks;
    let mut u = vec![0u8; T * len];
    let (mut sc, mut dw) = (vec![[0i8; 16]; T * blocks], vec![0f32; T * blocks]);
    for m in 0..T {
        for b in 0..blocks {
            let blk = &w[m * row_bytes + q6_k::BLOCK * b..][..q6_k::BLOCK];
            let to = &mut u[m * len + 256 * b..m * len + 256 * b + 256];
            to.iter_mut().zip(q6_k::unpack(blk)).for_each(|(d, v)| *d = (v + 32) as u8);
            sc[b * T + m] = core::array::from_fn(|g| blk[192 + g] as i8);
            dw[b * T + m] = q6_k::multiplier(blk);
        }
    }
    let zero = [0i32; T * T];
    let mut c = [[0i32; T * T]; 2];
    for (k, pair) in acts.chunks(2 * T).enumerate() {
        let groups: Vec<&[ActRow]> = pair.chunks(T).collect();
        let mut acc: [Acc; 2] = [[_mm512_setzero_ps(); T]; 2];
        for b in 0..blocks {
            let p = |g: usize| &packed[T * ((2 * k + g) * len + 256 * b)..];
            let s = |g: usize| pairs(packed, acts.len(), len, 2 * k + g, b);
            let rows = (&u[..], &sc[T * b..T * (b + 1)]);
            if groups.len() == 2 {
                sums::<2>(rows, len, b, ([p(0), p(1)], [s(0), s(1)]), &mut c);
            } else {
                sums::<1>(rows, len, b, ([p(0)], [s(0)]), &mut c);
            }
            for (j, group) in groups.iter().enumerate() {
                fold(&mut acc[j], (&zero, &c[j]), &dw[T * b..T * (b + 1)], group, b);
            }
        }
        for (j, group) in groups.iter().enumerate() {
            store(&acc[j], 2 * k + j, group.len(), acts.len(), out);
        }
    }
}
