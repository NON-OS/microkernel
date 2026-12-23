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
//! The town hall, where the user rules: a stepped podium filling its
//! block, a tower of warm-lit chambers on it, and a crown that burns amber
//! while sealed suites wait on the user approval and cyan once none do;
//! each law the user has made lights one more rib up the front of the tower.

use nonos_city::world::layout::{block_origin, HALL_BLOCK, PLOTS};
use nonos_city::City;

use super::building::FLOOR;
use super::facade::TESTED;
use super::gbuf::{Gbuf, Texel};
use super::iso::{View, TILE};
use super::palette::*;
use super::prism::{block, Block, Face};

/// The tower floors, and the two steps of the podium.
pub const FLOORS: i64 = 34;
const STEPS: [(i64, i64); 2] = [(52, 4), (40, 8)];

/// The middle of the block of the hall, in units.
pub fn middle() -> (i64, i64) {
    let (bx, by) = block_origin(HALL_BLOCK);
    let m = PLOTS as i64 * TILE / 2;
    (bx as i64 * TILE + m, by as i64 * TILE + m)
}

fn stone(f: Face, a: i64, up: i64) -> Texel {
    let lines = up % 4 == 0 || a % 8 == 0;
    let c = match f {
        Face::Top => mix(STEEL, MIST, 50 + (a % 2) as u32 * 20),
        _ if lines => mix(SLATE, VOID, 40),
        _ => mix(STEEL, MIST, 40),
    };
    Texel { albedo: c, emit: 0 }
}

pub fn draw(g: &mut Gbuf, view: &View, city: &City, deco: u64) {
    let (u, v) = middle();
    let mut z = 0;
    for (half, h) in STEPS {
        let b = Block { u0: u - half, v0: v - half, u1: u + half, v1: v + half, z0: z, z1: z + h };
        block(g, view, b, &mut stone);
        z += h;
    }
    let crown = if city.hall.pending.is_empty() { CYAN } else { AMBER };
    let ribs = city.hall.laws.len() as i64;
    let top = z + FLOORS * FLOOR;
    let tower = Block { u0: u - 14, v0: v - 14, u1: u + 14, v1: v + 14, z0: z, z1: top };
    block(g, view, tower, &mut |f, a, up| {
        let floor = up / FLOOR;
        let (rib, window) = (a % 7 == 3, up % FLOOR >= 2 && a % 7 != 3 && a % 7 != 0);
        match f {
            Face::Top => Texel { albedo: SLATE, emit: 0 },
            _ if rib && f == Face::Left && a / 7 < ribs => {
                Texel { albedo: CYAN, emit: ramp(CYAN).core }
            }
            _ if rib => Texel { albedo: mix(STEEL, MIST, 90), emit: 0 },
            _ if window && (floor + a / 7) % 3 != 0 => {
                Texel { albedo: TESTED, emit: scale(LAMP, 150) }
            }
            _ => Texel { albedo: mix(SLATE, STEEL, 120), emit: 0 },
        }
    });
    // The crown breathes only while a sealed suite waits for the user.
    let pulse =
        if city.hall.pending.is_empty() { 220 } else { 180 + ((deco / 90) % 16) as u32 * 4 };
    let ring = Block { u0: u - 10, v0: v - 10, u1: u + 10, v1: v + 10, z0: top, z1: top + 6 };
    block(g, view, ring, &mut |f, _, _| match f {
        Face::Top => Texel { albedo: VOID, emit: scale(ramp(crown).glow, 120) },
        _ => Texel { albedo: crown, emit: scale(ramp(crown).hot, pulse) },
    });
    let spire = Block { u0: u - 1, v0: v - 1, u1: u + 1, v1: v + 1, z0: top + 6, z1: top + 40 };
    block(g, view, spire, &mut |_, _, up| match up {
        u if u >= 32 => Texel { albedo: crown, emit: ramp(crown).hot },
        _ => Texel { albedo: mix(STEEL, MIST, 120), emit: 0 },
    });
}
