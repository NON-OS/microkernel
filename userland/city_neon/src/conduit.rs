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
//! The conduits of the plant: lines of light down the middle of the plant
//! the two streets of the block in the colour of the load, whose pulses run faster as the
//! engine load rises and stutter in a brownout.

use nonos_city::render::building::scramble;
use nonos_city::world::layout::PLOTS;

use super::gbuf::{kind, Gbuf, Texel};
use super::iso::{depth, View, TILE};
use super::lamps::BROWNOUT;
use super::palette::*;
use super::plant::load_colour;

/// Conduits down the middle of the two streets of the plant block, pulsing.
pub fn conduits(g: &mut Gbuf, view: &View, (bx, by): (i64, i64), load: u16, deco: u64) {
    let c = load_colour(load);
    // No load, no flow: the pulses stand still until the engine reports.
    let speed = load as i64 / 8;
    let side = (PLOTS as i64 + 1) * TILE;
    let line = |n: i64| -> (i64, i64) {
        let mid = PLOTS as i64 * TILE + TILE / 2;
        if n < side {
            (bx * TILE + n, by * TILE + mid)
        } else {
            (bx * TILE + mid, by * TILE + n - side)
        }
    };
    for n in 0..2 * side {
        let (u, v) = line(n);
        let pulse = (n + deco as i64 * speed / 1000).rem_euclid(24) < 4;
        let out =
            load >= BROWNOUT && scramble(n as u32 / 24, (deco / 120) as u32, 3).is_multiple_of(3);
        let k = match (pulse, out) {
            (_, true) => 30,
            (true, _) => 256,
            _ => 90,
        };
        let t = Texel { albedo: scale(c, k), emit: scale(ramp(c).core, k) };
        g.put(view.at(u, v, 0), depth(u, v) + 1, kind::STREET, 0, t);
    }
}
