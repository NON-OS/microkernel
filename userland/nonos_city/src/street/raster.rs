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
//! Filling a triangle with depth: edge functions stepped across its box in
//! sixteenth-pixel precision, depth kept as 1/z (larger is nearer), and the
//! the coordinates of the surface interpolated as u/z and v/z so a facade windows
//! keep their rows in perspective. Fog comes from 1/z too, with no divide.

use super::target::{Target, FOG_FROM};
use super::texel::{Coords, Run};
use crate::render::frame::mix;

/// One projected corner: screen x, y in sixteenths, 1/z, u/z and v/z.
#[derive(Debug, Clone, Copy)]
pub struct Projected {
    pub x: i64,
    pub y: i64,
    pub iz: i64,
    pub uz: i64,
    pub vz: i64,
}

/// What a surface looks like at (u, v), before fog.
pub trait Surface {
    fn at(&self, u: i64, v: i64) -> u32;
    /// Whether `at` reads its coordinates; a flat colour does not.
    fn varies(&self) -> bool;
}

fn edge(a: &Projected, b: &Projected, x: i64, y: i64) -> i64 {
    (b.x - a.x) * (y - a.y) - (b.y - a.y) * (x - a.x)
}

/// The columns from `from` up to `to` where an edge function worth `e` at
/// `from` and stepping `step` a column stays at or above zero.
fn span(e: i64, step: i64, from: i64, to: i64) -> (i64, i64) {
    match step {
        0 if e >= 0 => (from, to),
        0 => (to, to),
        s if s > 0 => (from + if e >= 0 { 0 } else { (-e + s - 1) / s }, to),
        s if e >= 0 => (from, to.min(from + e / -s + 1)),
        _ => (to, to),
    }
}

pub fn triangle(t: &mut Target, v: [Projected; 3], s: &impl Surface) {
    let area = edge(&v[0], &v[1], v[2].x, v[2].y);
    if area <= 0 {
        return;
    }
    let (w, h) = (t.width() as i64, t.height() as i64);
    let x0 = (v.iter().map(|p| p.x).min().unwrap_or(0) >> 4).max(0);
    let x1 = ((v.iter().map(|p| p.x).max().unwrap_or(0) >> 4) + 1).min(w);
    let y0 = (v.iter().map(|p| p.y).min().unwrap_or(0) >> 4).max(0);
    let y1 = ((v.iter().map(|p| p.y).max().unwrap_or(0) >> 4) + 1).min(h);
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let varies = s.varies();
    let flat = s.at(0, 0);
    let coords = Coords::new(v, area);
    // Per-pixel steps of each edge function along x, and of 1/z
    // numerator with them.
    let step = [-(v[2].y - v[1].y) * 16, -(v[0].y - v[2].y) * 16, -(v[1].y - v[0].y) * 16];
    // 1/z runs straight across the screen: stepped in 16.16 from a divide
    // a row, not worked out with one a pixel.
    let iz_step = step[0] * v[0].iz + step[1] * v[1].iz + step[2] * v[2].iz;
    let diz = (((iz_step as i128) << 16) / area as i128) as i64;
    for y in y0..y1 {
        let (px, py) = (x0 * 16 + 8, y * 16 + 8);
        let e0 =
            [edge(&v[1], &v[2], px, py), edge(&v[2], &v[0], px, py), edge(&v[0], &v[1], px, py)];
        // Only the run of this row inside all three edges is visited.
        let (mut lo, mut hi) = (x0, x1);
        for i in 0..3 {
            let (a, b) = span(e0[i], step[i], x0, x1);
            (lo, hi) = (lo.max(a), hi.min(b));
        }
        if lo >= hi {
            continue;
        }
        let k = lo - x0;
        let mut e = [e0[0] + step[0] * k, e0[1] + step[1] * k, e0[2] + step[2] * k];
        let izn = e[0] * v[0].iz + e[1] * v[1].iz + e[2] * v[2].iz;
        let mut izf = (((izn as i128) << 16) / area as i128) as i64;
        let haze = t.haze;
        let (px_row, depth_row) = t.rows(y as i32);
        let mut run = Run::default();
        for x in lo..hi {
            if varies && run.len == 0 {
                run = coords.run(&e, &step, hi - x);
            }
            let iz = izf >> 16;
            let i = x as usize;
            if depth_row[i] < iz as u32 {
                let c = if varies { s.at(run.u >> 16, run.v >> 16) } else { flat };
                depth_row[i] = iz as u32;
                let clear = (iz * FOG_FROM) >> 24;
                px_row[i] = if clear >= 256 { c } else { mix(haze, c, clear as u32) };
            }
            (run.u, run.v, run.len) = (run.u + run.du, run.v + run.dv, run.len - 1);
            e[0] += step[0];
            e[1] += step[1];
            e[2] += step[2];
            izf += diz;
        }
    }
}
