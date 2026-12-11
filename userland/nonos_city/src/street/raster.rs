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

use super::target::Target;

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
    // Per-pixel steps of each edge function along x.
    let step = [-(v[2].y - v[1].y) * 16, -(v[0].y - v[2].y) * 16, -(v[1].y - v[0].y) * 16];
    for y in y0..y1 {
        let (px, py) = (x0 * 16 + 8, y * 16 + 8);
        let mut e =
            [edge(&v[1], &v[2], px, py), edge(&v[2], &v[0], px, py), edge(&v[0], &v[1], px, py)];
        for x in x0..x1 {
            if e[0] >= 0 && e[1] >= 0 && e[2] >= 0 {
                let iz = (e[0] * v[0].iz + e[1] * v[1].iz + e[2] * v[2].iz) / area;
                if t.nearer(x as i32, y as i32, iz) {
                    let c = if varies {
                        let uz = e[0] as i128 * v[0].uz as i128
                            + e[1] as i128 * v[1].uz as i128
                            + e[2] as i128 * v[2].uz as i128;
                        let vz = e[0] as i128 * v[0].vz as i128
                            + e[1] as i128 * v[1].vz as i128
                            + e[2] as i128 * v[2].vz as i128;
                        let den = (iz as i128 * area as i128).max(1);
                        s.at((uz / den) as i64, (vz / den) as i64)
                    } else {
                        s.at(0, 0)
                    };
                    t.put(x as i32, y as i32, iz, c);
                }
            }
            e[0] += step[0];
            e[1] += step[1];
            e[2] += step[2];
        }
    }
}
