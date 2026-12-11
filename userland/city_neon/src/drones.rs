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
//! The construction drones of a building still rising: two circle its
//! top in the magenta of the scaffold, their lights blinking, for as long as its
//! last record keeps it rising.

use super::gbuf::{kind, Gbuf, Texel};
use super::iso::{depth, View};
use super::palette::*;

fn dot(g: &mut Gbuf, view: &View, (u, v, z): (i64, i64, i64), t: Texel) {
    g.put(view.at(u, v, z), depth(u, v) + 2, kind::LEFT, z.min(999) as i16, t);
}

fn drone(g: &mut Gbuf, view: &View, at: (i64, i64, i64), light: u32, on: bool) {
    dot(g, view, at, Texel { albedo: MIST, emit: 0 });
    let (x, y) = view.at(at.0, at.1, at.2);
    let lamp = Texel { albedo: light, emit: if on { ramp(light).hot } else { ramp(light).spill } };
    let near = depth(at.0, at.1) + 2;
    g.put((x, y - 1), near, kind::LEFT, at.2.min(999) as i16, lamp);
    // The glow of the lamp only where the drone shows: one behind a nearer wall
    // lights nothing, whichever was drawn first.
    let shows = |i: usize| g.depth.get(i) == Some(&near);
    if on && y >= 1 && x >= 0 && (x as usize) < g.w && shows((y - 1) as usize * g.w + x as usize) {
        g.shine((x, y - 1), scale(light, 120));
    }
}

/// The construction drones round a rising building top of side `w`,
/// corner (u, v), `z` up.
pub fn builders(g: &mut Gbuf, view: &View, (u, v, z): (i64, i64, i64), w: i64, deco: u64) {
    let round = 4 * (w + 8);
    for k in 0..2i64 {
        let d = (deco as i64 / 40 + k * round / 2).rem_euclid(round);
        let side = w + 8;
        let (du, dv) = match d / side {
            0 => (d, 0),
            1 => (side, d - side),
            2 => (3 * side - d, side),
            _ => (0, 4 * side - d),
        };
        drone(
            g,
            view,
            (u - 4 + du, v - 4 + dv, z + 6 + k * 3),
            MAGENTA,
            (deco / 250 + k as u64).is_multiple_of(2),
        );
    }
}
