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

//! The screen pass: the quarter size background read between its samples,
//! the mark tile scaled over it, in display bytes, three channels to a word
//! in 16 bit lanes so one multiply blends all three.

use alloc::vec;
use alloc::vec::Vec;

use crate::tile::{Tile, COVER};

/// Where the tile lands: its top left in frame pixels, and tile pixels per
/// frame pixel.
pub struct Place {
    pub x0: f32,
    pub y0: f32,
    pub scale: f32,
}

const NONE: u32 = u32::MAX;

/// For each of `n` frame pixels along an axis: the sample it reads and its
/// weight toward the next, in 256ths; NONE where it falls outside.
fn axis(n: usize, scale: f32, off: f32, max: usize) -> Vec<(u32, u32)> {
    (0..n)
        .map(|i| {
            let f = (i as f32 + 0.5 - off) * scale - 0.5;
            if f < 0.0 || f >= (max - 1) as f32 {
                (NONE, 0)
            } else {
                (f as u32, ((f - (f as u32) as f32) * 256.0) as u32)
            }
        })
        .collect()
}

/// From `a` toward `b` by `t` of 256, all three lanes in one multiply; no
/// lane can carry into the next.
fn lerp(a: u64, b: u64, t: u32) -> u64 {
    let t = t as u64;
    ((a * (256 - t) + b * t) >> 8) & 0x00FF_00FF_00FF
}

/// Each lane over 255 back to 255.
fn sat(c: u64) -> u64 {
    let lane = |s: u32| ((c >> s) & 0x1FF).min(255) << s;
    lane(32) | lane(16) | lane(0)
}

pub fn composite(
    px: &mut [u32],
    stride: usize,
    w: u32,
    h: u32,
    back: (&[u64], usize, usize),
    mark: (&[u64], &Tile),
    at: Place,
) {
    let ((bg, qw, qh), (mk, tile)) = (back, mark);
    let ts = tile.size as usize;
    let cover = tile.plane(COVER);
    let edge = |v: (u32, u32), n: usize| if v.0 == NONE { ((n - 1) as u32, 0) } else { v };
    let (bx, by) = (axis(w as usize, 0.25, 0.0, qw + 1), axis(h as usize, 0.25, 0.0, qh + 1));
    let (tx, ty) = (axis(w as usize, at.scale, at.x0, ts), axis(h as usize, at.scale, at.y0, ts));
    let mut row = vec![0u64; qw];
    for y in 0..h as usize {
        let (byi, byw) = edge(by[y], qh);
        let (r0, r1) = (byi as usize * qw, (byi as usize + 1).min(qh - 1) * qw);
        for (i, v) in row.iter_mut().enumerate() {
            *v = lerp(bg[r0 + i], bg[r1 + i], byw);
        }
        let (tyi, tyw) = ty[y];
        let out = &mut px[y * stride..y * stride + w as usize];
        for (x, o) in out.iter_mut().enumerate() {
            let (bxi, bxw) = edge(bx[x], qw);
            let i = bxi as usize;
            let mut c = lerp(row[i], row[(i + 1).min(qw - 1)], bxw);
            let (txi, txw) = tx[x];
            if txi != NONE && tyi != NONE {
                let (i, j) = (txi as usize, tyi as usize);
                let (a, b) = (j * ts + i, (j + 1) * ts + i);
                let m = lerp(lerp(mk[a], mk[a + 1], txw), lerp(mk[b], mk[b + 1], txw), tyw);
                let cv = cover[a] as u32;
                /* What the mark leaves of the background, plus the mark,
                already weighted by its coverage when it was lit. */
                c = sat(lerp(c, 0, cv + (cv >> 7)) + m);
            }
            *o = 0xFF00_0000
                | ((c >> 16) & 0xFF_0000) as u32
                | ((c >> 8) & 0xFF00) as u32
                | (c & 0xFF) as u32;
        }
    }
}
