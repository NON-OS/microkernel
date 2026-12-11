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

use crate::lanes::{axis, lerp, sat, NONE};
pub use crate::place::Place;
use crate::tile::{Tile, COVER};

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
    let by = axis(h as usize, 0.25, 0.0, qh + 1);
    let (tx, ty) = (axis(w as usize, at.scale, at.x0, ts), axis(h as usize, at.scale, at.y0, ts));
    /* The columns the tile covers, one span for every row. */
    let xa = tx.iter().position(|t| t.0 != NONE).unwrap_or(w as usize);
    let xb = tx.iter().rposition(|t| t.0 != NONE).map_or(xa, |x| x + 1);
    let (mut row, mut wide) = (vec![0u64; qw], vec![0u64; qw * 4]);
    let span = xb - xa;
    let (mut upper, mut lower) = (vec![0u64; span], vec![0u64; span]);
    let (mut ucover, mut lcover) = (vec![0u8; span], vec![0u8; span]);
    let mut cached = usize::MAX;
    let sq = |v: f32| (v * v * 0.55 * 4096.0) as u32;
    let vcol: Vec<u32> = (0..w).map(|x| sq(((x as f32 + 0.5) / w as f32 - 0.5) * 1.6)).collect();
    let vrow: Vec<u32> = (0..h).map(|y| sq((y as f32 + 0.5) / h as f32 - 0.5)).collect();
    let root: [u32; 257] =
        core::array::from_fn(|i| (crate::math::sqrt(i as f32 / 256.0) * 256.0) as u32);
    let across = |out: &mut [u64], cov: &mut [u8], j: usize| {
        let j = j.min(ts - 1);
        for (k, x) in (xa..xb).enumerate() {
            let (txi, txw) = tx[x];
            let a = j * ts + txi as usize;
            out[k] = lerp(mk[a], mk[a + 1], txw);
            cov[k] = cover[a];
        }
    };
    for y in 0..h as usize {
        let (byi, byw) = edge(by[y], qh);
        let (r0, r1) = (byi as usize * qw, (byi as usize + 1).min(qh - 1) * qw);
        for (i, v) in row.iter_mut().enumerate() {
            *v = lerp(bg[r0 + i], bg[r1 + i], byw);
        }
        /* Four times as wide, by the fixed weights a quarter size sample
        spreads over its four pixels: 5/8 and 7/8 of the way from the
        sample before, 1/8 and 3/8 toward the one after. */
        for i in 0..qw {
            let (p, c, n) = (row[i.saturating_sub(1)], row[i], row[(i + 1).min(qw - 1)]);
            wide[i * 4] = lerp(p, c, 160);
            wide[i * 4 + 1] = lerp(p, c, 224);
            wide[i * 4 + 2] = lerp(c, n, 32);
            wide[i * 4 + 3] = lerp(c, n, 96);
        }
        let (tyi, tyw) = ty[y];
        if tyi != NONE {
            let j = tyi as usize;
            /* Tile rows j and j + 1 across the span, interpolated along x
            once and kept while the screen rows stay between them. */
            if cached != j {
                if cached.wrapping_add(1) == j {
                    core::mem::swap(&mut upper, &mut lower);
                    core::mem::swap(&mut ucover, &mut lcover);
                } else {
                    across(&mut upper, &mut ucover, j);
                }
                across(&mut lower, &mut lcover, j + 1);
                cached = j;
            }
            for (k, x) in (xa..xb).enumerate() {
                let m = lerp(upper[k], lower[k], tyw);
                let cv = ucover[k] as u32;
                /* What the mark leaves of the background, plus the mark,
                already weighted by its coverage when it was lit. */
                wide[x] = sat(lerp(wide[x], 0, cv + (cv >> 7)) + m);
            }
        }
        /* The lens vignette: 1 less 0.55 of the squared distance from the
        centre, as a column and a row table; in display bytes, its root. */
        let vy = vrow[y];
        let out = &mut px[y * stride..y * stride + w as usize];
        for ((o, &c), &vx) in out.iter_mut().zip(&wide).zip(&vcol) {
            let c = lerp(0, c, root[((4096 - vx - vy) >> 4) as usize]);
            *o = 0xFF00_0000
                | ((c >> 16) & 0xFF_0000) as u32
                | ((c >> 8) & 0xFF00) as u32
                | (c & 0xFF) as u32;
        }
    }
}
