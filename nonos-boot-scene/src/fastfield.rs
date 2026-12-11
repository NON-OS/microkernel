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

//! The backlight and the cipher field in integers, at a quarter of the
//! frame size: per row, each plane meets the row once; along the row the
//! position on the plane steps by a fixed point add; a character cell is
//! worked out once when the row enters it; a stroke is a byte of the glyph
//! distance atlas through the ink table of its plane. Light in 4096ths.

use alloc::vec::Vec;

use crate::atlas::{AH, AW};
use crate::cell::{cell, Memo};
use crate::cipher::{Field, CELL_H, CELL_W};
use crate::math::floor;
use crate::particles::hash;
use crate::scene::{cam, FOCAL};

/// The two planes: depth, softness, the share of their light, their clock.
const PLANES: [(f32, f32, f32, f32); 2] = [(2.4, 1.0, 1.0, 1.0), (5.5, 3.5, 0.55, 0.7)];

/// Draw the field and the backlight for `f` into `out`, `qw` by `qh`
/// samples of linear light, for a frame `w` by `h`.
pub fn background(
    f: &Field<'_>,
    sdf: &[u8],
    out: &mut Vec<[u32; 3]>,
    qw: usize,
    qh: usize,
    w: u32,
    h: u32,
) {
    out.clear();
    out.resize(qw * qh, [0; 3]);
    let light = [f.look.light.x, f.look.light.y, f.look.light.z];
    let lit = |v: f32| (v * 4096.0) as u32;
    let c = cam();
    for (z, soft, share, clock) in PLANES {
        let t = f.t * clock;
        /* The ink of a stroke byte: an edge as wide as a sample, softer far. */
        let grid = CELL_H * 0.76 / 12.0;
        let aa = (f.px_angle * (z - f.eye.z) / grid).max(0.05) * soft;
        let ink: [u32; 256] = core::array::from_fn(|b| {
            lit(((0.5 - (b as f32 / 16.0 - 0.55) / aa).clamp(0.0, 1.0)) * share) >> 4
        });
        for qy in 0..qh {
            let v = (h as f32 * 0.5 - qy as f32 * 4.0 - 2.0) * 2.0 / h as f32;
            let rd = c.f * FOCAL + c.up * v;
            if rd.z <= 0.0 {
                continue;
            }
            let tz = (z - f.eye.z) / rd.z;
            let py = f.eye.y + rd.y * tz;
            /* x on the plane, in cells, 16.16, and its step per sample. */
            let u0 = (2.0 - w as f32 * 0.5) * 2.0 / h as f32;
            let mut xf = ((f.eye.x + u0 * tz) / CELL_W * 65536.0) as i64;
            let dx = (8.0 / h as f32 * tz / CELL_W * 65536.0) as i64;
            let mut memo = Memo::EMPTY;
            let (mut gy, mut tint) = (0usize, [0u32; 3]);
            for qx in 0..qw {
                let colx = xf >> 16;
                let fx = (xf & 0xFFFF) as i64;
                xf += dx;
                if memo.key.0 != colx as i32 {
                    let speed = 0.10 + 0.30 * hash(colx as i32 as u32, 41);
                    let vv = (py + t * speed) / CELL_H;
                    let rowf = floor(vv);
                    memo = cell(f, colx as f32, rowf, speed, t);
                    memo.key.0 = colx as i32;
                    /* The glyph row this plane row reads, for the whole cell. */
                    let gyf = ((1.0 - (vv - rowf)) - 0.12) / 0.76 * 12.0;
                    gy = (((gyf + 1.0) / 14.0 * (AH - 1) as f32) as i64).clamp(0, AH as i64 - 1)
                        as usize;
                    tint = core::array::from_fn(|i| lit(light[i] * memo.cyan + memo.white));
                }
                /* The glyph column from the place across the cell: the cell
                from 0.18 to 0.82 is the glyph box, 48.75 atlas samples a
                cell, the box starting 4.875 samples in. */
                let gx = (fx * 195 / 4 - 319_488) >> 16;
                let ix = (gx.clamp(0, AW as i64 - 1)) as usize;
                let b = sdf[(memo.digit as usize & 15) * AW * AH + gy * AW + ix];
                let k = ink[b as usize];
                if k > 0 {
                    let o = &mut out[qy * qw + qx];
                    for i in 0..3 {
                        o[i] += (tint[i] * k) >> 8;
                    }
                }
            }
        }
    }
    crate::backlight::add(f.look, out, qw, qh, w, h);
}
