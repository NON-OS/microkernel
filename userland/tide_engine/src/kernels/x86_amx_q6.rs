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
//! Q6_K sixteen rows against a packed batch: values unpacked once per
//! task to -32..31, sixteen-value sub-blocks with their own signed scales,
//! folded as `x86_amx_rows` folds.

use super::batch::ActRow;
use super::tiles::TILE_ROWS as T;
use super::x86_amx_tile::Tiles;
use super::x86_amx_four::Four;
use super::x86_amx_k::unpacked;
use super::x86_amx_rows::{add_scaled, per_act, plus, store, Acc, Sums};
use crate::quant::q6_k;
use core::arch::x86_64::*;

/// # Safety
/// As `x86_amx_rows::q8_0`.
#[target_feature(enable = "avx512f,avx512bw,avx512vl")]
pub(super) unsafe fn q6_k(
    w: &[u8],
    row_bytes: usize,
    acts: &[ActRow],
    packed: &[i8],
    out: &mut [f32],
) {
    let blocks = row_bytes / q6_k::BLOCK;
    let len = 256 * blocks;
    let (q, facts) = unpacked(
        w,
        row_bytes,
        q6_k::BLOCK,
        |b, d| d.copy_from_slice(&q6_k::unpack(b)),
        |b| (core::array::from_fn::<i32, 16, _>(|s| b[192 + s] as i8 as i32), q6_k::multiplier(b)),
    );
    // SAFETY: the contract of the caller.
    let tiles = unsafe { Tiles::begin(16) };
    let mut c: [Four; 4] = [[[0; T * T]; 4]; 4];
    for (g, group) in acts.chunks(T).enumerate() {
        let mut acc: Acc = [_mm512_setzero_ps(); T];
        for b in 0..blocks {
            let rows = &facts[T * b..T * (b + 1)];
            let mut isum: Sums = [_mm512_setzero_si512(); T];
            for (h, c) in c.iter_mut().enumerate() {
                let at = 256 * b + 64 * h;
                // SAFETY: as in `q4_k`, four runs of sixteen values and of
                // 256 packed bytes.
                unsafe {
                    let b = packed.as_ptr().add(T * (g * len + at));
                    tiles.four(q.as_ptr().add(at).cast(), 16, len, b, T * 16, c)
                };
            }
            for (s, c) in c.iter().flatten().enumerate() {
                add_scaled(&mut isum, c, |m| rows[m].0[s]);
            }
            let da = per_act(group, |a| a.d[b]);
            for (m, row) in acc.iter_mut().enumerate() {
                *row = plus(*row, isum[m], rows[m].1, da);
            }
        }
        store(&acc, g, group.len(), acts.len(), out);
    }
}
