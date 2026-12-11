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
//! The sea round the city: wherever no ground or building was drawn, the
//! frame looks down onto open water at street level, the harbour water
//! carried out to the haze, so the city stands as an island and its edge
//! towers mirror in it. Worked per pixel back through the projection, so it
//! costs the same at every distance.

use super::gbuf::{kind, Gbuf};
use super::harbour::water;
use super::iso::{depth, View};
use super::palette::{mix, scale, NIGHT};

/// Fills every pixel still showing sky with the sea under it.
pub fn sea(g: &mut Gbuf, view: &View, now: u64) {
    let k = view.step();
    for y in 0..g.h {
        // On the ground, a row is u + v = across and a column u - v = down.
        let across = (y as i64 - view.oy) * k * 2;
        for x in 0..g.w {
            let i = y * g.w + x;
            if g.kind[i] != kind::SKY {
                continue;
            }
            let down = (x as i64 - view.ox) * k;
            let (u, v) = ((across + down) / 2, (across - down) / 2);
            let t = water(u, v, now);
            g.depth[i] = depth(u, v);
            g.kind[i] = kind::STREET;
            // Open water is calmer and darker than that of the harbour, and its
            // crests go out with distance before they shimmer.
            g.albedo[i] = mix(NIGHT, t.albedo, 150);
            g.emit[i] = if view.out == 0 { scale(t.emit, 128) } else { 0 };
        }
    }
}
