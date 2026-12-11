// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The light behind the mark in integers: a soft bloom on black whose two
//! lobes are each a product of a column and a row table, so a frame works
//! out one exponential a column and a row, not one a sample.

use alloc::vec::Vec;

use crate::look::Look;
use crate::math::exp;

/// Add the backlight of `look` to `out`, `qw` by `qh` samples of a frame
/// `w` by `h`, in 4096ths.
pub fn add(look: &Look, out: &mut [[u32; 3]], qw: usize, qh: usize, w: u32, h: u32) {
    let light = [look.light.x, look.light.y, look.light.z];
    let lit = |v: f32| (v * 4096.0) as u32;
    /* The backlight, separable: a column and a row table per lobe. */
    let col = |k: f32| -> Vec<u32> {
        let sq = |v: f32| v * v;
        (0..qw)
            .map(|qx| lit(exp(-sq((qx as f32 * 4.0 + 2.0 - w as f32 * 0.5) / h as f32) * 0.7 * k)))
            .collect()
    };
    let row = |k: f32| -> Vec<u32> {
        let sq = |v: f32| v * v;
        (0..qh)
            .map(|qy| lit(exp(-sq((h as f32 * 0.47 - qy as f32 * 4.0 - 2.0) / h as f32) * k)))
            .collect()
    };
    let (c14, r14, c60, r60) = (col(14.0), row(14.0), col(60.0), row(60.0));
    let back: [u32; 3] = core::array::from_fn(|i| lit(light[i] * look.halo));
    for qy in 0..qh {
        for qx in 0..qw {
            let shape =
                ((c14[qx] * r14[qy]) >> 12) * 90 / 4096 + ((c60[qx] * r60[qy]) >> 12) * 123 / 4096;
            let o = &mut out[qy * qw + qx];
            for i in 0..3 {
                o[i] += (back[i] * shape) >> 12;
            }
        }
    }
}
