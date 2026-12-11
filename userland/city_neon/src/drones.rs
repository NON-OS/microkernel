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
//! Drones and walkers. Over every block two drones cross between plots
//! high above the roofs, their light blinking; round the top of every
//! building still rising its construction drones circle in the scaffold
//! magenta; and people walk the pavements by the kerb.

use nonos_city::render::building::scramble;
use nonos_city::world::layout::PLOTS;

use super::chunks::Key;
use super::gbuf::{kind, Gbuf, Texel};
use super::iso::{depth, View, TILE};
use super::lanes::{pavements, place};
use super::palette::*;

/// Drones' height over the street, and the walkers on a pavement.
const HIGH: i64 = 96;
const WALKERS: u32 = 6;

fn dot(g: &mut Gbuf, view: &View, (u, v, z): (i64, i64, i64), t: Texel) {
    g.put(view.at(u, v, z), depth(u, v) + 2, kind::LEFT, z.min(999) as i16, t);
}

fn drone(g: &mut Gbuf, view: &View, at: (i64, i64, i64), light: u32, on: bool) {
    dot(g, view, at, Texel { albedo: MIST, emit: 0 });
    let (x, y) = view.at(at.0, at.1, at.2);
    let lamp = Texel { albedo: light, emit: if on { ramp(light).hot } else { ramp(light).spill } };
    g.put((x, y - 1), depth(at.0, at.1) + 2, kind::LEFT, at.2.min(999) as i16, lamp);
    if on {
        g.shine((x, y - 1), scale(light, 120));
    }
}

/// Two drones over block `b`, each crossing between two of its plots and
/// back, at `now`.
pub fn drones(g: &mut Gbuf, view: &View, blocks: &[Key], now: u64) {
    let side = PLOTS as i64 * TILE;
    for &b in blocks {
        for k in 0..2u32 {
            let s = scramble(b.0 as u32, b.1 as u32, k + 70);
            let a = ((s % side as u32) as i64, (s >> 8) as i64 % side);
            let c = ((s >> 16) as i64 % side, (s >> 4) as i64 % side);
            let span = 4000 + (s % 3000) as u64;
            let t = (now + s as u64) % (2 * span);
            let f = if t < span { t } else { 2 * span - t } as i64;
            let o = (b.0 * 8 * TILE, b.1 * 8 * TILE);
            let (u, v) = (
                o.0 + a.0 + (c.0 - a.0) * f / span as i64,
                o.1 + a.1 + (c.1 - a.1) * f / span as i64,
            );
            drone(
                g,
                view,
                (u, v, HIGH + (s % 30) as i64),
                LAMP,
                (now / 400 + k as u64).is_multiple_of(3),
            );
        }
    }
}

/// The construction drones round a rising building top of side `w`,
/// corner (u, v), `z` up.
pub fn builders(g: &mut Gbuf, view: &View, (u, v, z): (i64, i64, i64), w: i64, now: u64) {
    let round = 4 * (w + 8);
    for k in 0..2i64 {
        let d = (now as i64 / 40 + k * round / 2).rem_euclid(round);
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
            (now / 250 + k as u64).is_multiple_of(2),
        );
    }
}

/// People on the pavements of the blocks in sight.
pub fn walkers(g: &mut Gbuf, view: &View, blocks: &[Key], now: u64) {
    for &b in blocks {
        let seed = scramble(b.0 as u32, b.1 as u32, 83);
        for (n, l) in pavements(b).iter().enumerate() {
            for k in 0..WALKERS {
                let speed = 6 + (scramble(seed, k, 1) % 5) as i64;
                let (u, v) = l.at(place(l, k, seed ^ n as u32, speed, now));
                let coat = [SLATE, STEEL, mix(STEEL, MAGENTA, 50), mix(STEEL, AMBER, 40)]
                    [(scramble(seed, k, 2) % 4) as usize];
                for z in 0..3 {
                    dot(
                        g,
                        view,
                        (u, v, z),
                        Texel { albedo: if z == 2 { mix(LAMP, MIST, 90) } else { coat }, emit: 0 },
                    );
                }
            }
        }
    }
}
