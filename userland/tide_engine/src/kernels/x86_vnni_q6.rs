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
//! Q6_K rows, sixteen at a time, against a packed batch on AVX-512 VNNI. The rows'
//! values plus 32 are summed a 16-value sub-block at a time and scaled
//! after (`x86_vnni_q6_sums`), half the products of the tile unit split
//! runs, exactly the same integers: the sum stands as the lo tile beside a
//! zero hi tile, so the AMX kernel fold (64 hi + lo) and store give
//! the bits of every other class.

use super::batch::ActRow;
use super::tiles::TILE_ROWS as T;
use super::tiles_sums::pairs;
use super::x86_amx_q6::fold;
use super::x86_amx_rows::Acc;
use super::x86_out::Out;
use super::x86_vnni_q6_sums::sums;
use crate::quant::q6_k;
use alloc::vec;
use alloc::vec::Vec;
use core::arch::x86_64::*;

/// Whole tiles of sixteen rows (`w.len() / row_bytes` of them, as
/// `Kernels::rows` checked) against the packed batch, each pair of
/// activation groups meeting every tile in turn while it is in cache.
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vnni,avx2,f16c")]
pub(super) fn q6_k(w: &[u8], row_bytes: usize, acts: &[ActRow], packed: &[i8], mut out: Out) {
    let blocks = row_bytes / q6_k::BLOCK;
    let (len, rows) = (256 * blocks, w.len() / row_bytes);
    let mut u = vec![0u8; rows * len];
    let (mut sc, mut dw) = (vec![[0i8; 16]; rows * blocks], vec![0f32; rows * blocks]);
    for r in 0..rows {
        let (t, m) = (r / T, r % T);
        for b in 0..blocks {
            let blk = &w[r * row_bytes + q6_k::BLOCK * b..][..q6_k::BLOCK];
            let to = &mut u[r * len + 256 * b..r * len + 256 * b + 256];
            to.iter_mut().zip(q6_k::unpack(blk)).for_each(|(d, v)| *d = (v + 32) as u8);
            sc[(t * blocks + b) * T + m] = core::array::from_fn(|g| blk[192 + g] as i8);
            dw[(t * blocks + b) * T + m] = q6_k::multiplier(blk);
        }
    }
    for k in 0..acts.len().div_ceil(2 * T) {
        for t in 0..rows / T {
            let span = T * t * blocks..T * (t + 1) * blocks;
            let tile = (&u[T * t * len..T * (t + 1) * len], &sc[span.clone()], &dw[span]);
            pair(tile, (len, blocks), acts, packed, k, (&mut out, t));
        }
    }
}

/// Tile `(u, sc, dw)` against activation groups 2k and 2k + 1.
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vnni,avx2,f16c")]
fn pair(
    (u, sc, dw): (&[u8], &[[i8; 16]], &[f32]),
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
        let p = |g: usize| &packed[T * ((2 * k + g) * len + 256 * b)..];
        let s = |g: usize| pairs(packed, acts.len(), len, 2 * k + g, b);
        let rows = (u, &sc[T * b..T * (b + 1)]);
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
        out.tile(&acc[j], (2 * k + j, group.len(), acts.len()), t);
    }
}
