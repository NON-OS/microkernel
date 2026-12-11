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
//! The power plant, which the load drives of the engine: two cooling towers
//! narrowing to a waist and flaring to a rim, their cores glowing cyan at
//! ease, amber above six tenths and red above nine, steam rising from them,
//! a reactor hall between, and conduits down the middle of the plant
//! streets whose pulses run faster with the load and stutter in a brownout.

use nonos_city::world::layout::{block_origin, PLANT_BLOCK};

use super::gbuf::{Gbuf, Texel};
use super::iso::{View, TILE};
use super::palette::*;
use super::prism::{block, Block, Face};

/// A cooling tower height and its widest half, in units.
const HIGH: i64 = 120;
const WIDE: i64 = 26;

/// The colour of the load, in thousandths.
pub fn load_colour(load: u16) -> u32 {
    match load {
        0..=599 => CYAN,
        600..=899 => AMBER,
        _ => RED,
    }
}

/// A cooling tower half width `z` up: wide at the foot, narrow at two
/// thirds, flaring to the rim.
pub fn half(z: i64) -> i64 {
    let w = HIGH * 2 / 3;
    let d = (z - w).abs() * 256 / w.max(1);
    WIDE / 2 + WIDE / 2 * d * d / 65536
}

/// A pixel of the shell of a cooling tower, the slice at `z`; its rim glows.
fn shell(c: u32, z: i64, (f, a, up): (Face, i64, i64)) -> Texel {
    let rim = z + 6 >= HIGH;
    match f {
        Face::Top if rim => Texel { albedo: c, emit: ramp(c).glow },
        Face::Top => Texel { albedo: VOID, emit: 0 },
        _ if rim && up >= 4 => Texel { albedo: c, emit: ramp(c).core },
        _ => Texel {
            albedo: mix(STEEL, MIST, 40 + (z / 6 % 2) as u32 * 25 + (a % 5 == 0) as u32 * 30),
            emit: 0,
        },
    }
}

fn cooling(g: &mut Gbuf, view: &View, (u, v): (i64, i64), (c, load): (u32, u16), deco: u64) {
    for z in (0..HIGH).step_by(6) {
        let (h, n) = (half(z), half(z) * 7 / 10);
        // Two crossed boxes make each slice an octagon, so it reads round.
        for (hu, hv) in [(h, n), (n, h)] {
            let b = Block { u0: u - hu, v0: v - hv, u1: u + hu, v1: v + hv, z0: z, z1: z + 6 };
            block(g, view, b, &mut |f, a, up| shell(c, z, (f, a, up)));
        }
    }
    // Steam only while the engine reports load.
    for k in 0..if load == 0 { 0 } else { 6u64 } {
        let age = (deco / 60 + k * 13) % 60;
        let (x, y) = view.at(u, v, HIGH + age as i64);
        let r = 2 + age as i64 / 8;
        for dx in -r..=r {
            for dy in -r..=r {
                if dx * dx + dy * dy <= r * r {
                    g.shine((x + dx, y + dy), scale(mix(MIST, c, 60), (60 - age as u32) * 2));
                }
            }
        }
    }
}

pub fn draw(g: &mut Gbuf, view: &View, load: u16, deco: u64) {
    let (bx, by) = block_origin(PLANT_BLOCK);
    let at =
        |px: i64, py: i64| ((bx as i64 + px) * TILE + TILE / 2, (by as i64 + py) * TILE + TILE / 2);
    let c = load_colour(load);
    let hall = {
        let (u, v) = at(3, 3);
        Block { u0: u - 20, v0: v - 12, u1: u + 20, v1: v + 12, z0: 0, z1: 24 }
    };
    block(g, view, hall, &mut |f, a, up| match f {
        Face::Top => Texel { albedo: SLATE, emit: 0 },
        _ if up == 16 || up == 17 => Texel { albedo: c, emit: ramp(c).core },
        _ => Texel { albedo: mix(STEEL, VOID, 40 + (a % 6 == 0) as u32 * 40), emit: 0 },
    });
    cooling(g, view, at(1, 5), (c, load), deco);
    cooling(g, view, at(5, 1), (c, load), deco + 700);
    super::conduit::conduits(g, view, (bx as i64, by as i64), load, deco);
}
