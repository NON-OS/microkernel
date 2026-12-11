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
//! The harbour, where builds ship: moving water that mirrors what stands
//! over it, three piers, and a ship for each recent build, its cargo cyan if
//! signed, a red mast light if failed, sailing out a minute after.

use nonos_city::render::building::scramble;
use nonos_city::world::layout::{block_origin, HARBOUR_BLOCK, PLOTS};
use nonos_city::world::Ship;

use super::chunks::{key, Key};
use super::gbuf::{kind, Gbuf, Texel};
use super::iso::{depth, View, TILE};
use super::palette::*;
use super::prism::{block, flat, Block, Face};

/// How long a ship stays at its berth, and how fast it then sails.
pub const DOCKED_MS: u64 = 60_000;
const SAIL: i64 = 12;
const PIERS: i64 = 3;

/// The chunk of the harbour.
pub fn chunk() -> Key {
    let (x, y) = block_origin(HARBOUR_BLOCK);
    key(x as i64, y as i64)
}

/// A water pixel at (u, v): deep teal, with swells rolling across it and
/// their crests catching a little cyan, drifting with the clock.
pub fn water(u: i64, v: i64, now: u64) -> Texel {
    let wobble = ((u / 3 + (now / 160) as i64).rem_euclid(8) - 4).abs();
    let phase = (v * 3 + wobble + (now / 240) as i64).rem_euclid(23);
    let deep = mix(DUSK, 0x0016_4258, 110);
    let glint = scramble(u as u32, v as u32, (now / 400) as u32).is_multiple_of(211);
    match phase {
        _ if glint => Texel { albedo: MIST, emit: scale(CYAN, 40) },
        0 => Texel { albedo: mix(MIST, CYAN, 90), emit: scale(CYAN, 30) },
        1..=3 => Texel { albedo: mix(deep, MIST, 80), emit: 0 },
        _ => Texel { albedo: deep, emit: 0 },
    }
}

/// The water tile of the harbour (tx, ty).
pub fn tile(g: &mut Gbuf, view: &View, (tx, ty): (i64, i64), now: u64) {
    let (u0, v0) = (tx * TILE, ty * TILE);
    let b = Block { u0, v0, u1: u0 + TILE, v1: v0 + TILE, z0: 0, z1: 0 };
    flat(g, view, b, kind::STREET, &mut |a, c| water(u0 + a, v0 + c, now));
}

fn hull(g: &mut Gbuf, view: &View, (u, v): (i64, i64), ship: &Ship, seed: u32) {
    let body = Block { u0: u, v0: v, u1: u + 26, v1: v + 8, z0: 0, z1: 4 };
    block(g, view, body, &mut |f, a, _| match f {
        Face::Top => Texel { albedo: mix(SLATE, STEEL, 120), emit: 0 },
        _ if a % 6 == 0 => Texel { albedo: mix(STEEL, MIST, 60), emit: 0 },
        _ => Texel { albedo: mix(VOID, SLATE, 160), emit: 0 },
    });
    let cargo = if ship.sealed { CYAN } else { mix(STEEL, AMBER, 70) };
    for k in 0..3 {
        let c = Block {
            u0: u + 3 + k * 5,
            v0: v + 1,
            u1: u + 7 + k * 5,
            v1: v + 7,
            z0: 4,
            z1: 8 + (seed >> k) as i64 % 3,
        };
        block(g, view, c, &mut |f, _, up| match (f, ship.sealed && up == 1) {
            (_, true) => Texel { albedo: cargo, emit: ramp(cargo).core },
            (Face::Top, _) => Texel { albedo: mix(cargo, MIST, 120), emit: 0 },
            _ => Texel { albedo: mix(cargo, VOID, 150), emit: 0 },
        });
    }
    let house = Block { u0: u + 19, v0: v + 1, u1: u + 24, v1: v + 7, z0: 4, z1: 12 };
    block(g, view, house, &mut |f, a, up| match f {
        Face::Top => Texel { albedo: STEEL, emit: 0 },
        _ if up % 3 == 1 && a % 2 == 0 => Texel { albedo: LAMP, emit: scale(LAMP, 200) },
        _ => Texel { albedo: mix(SLATE, STEEL, 100), emit: 0 },
    });
    let mast = if ship.ok { LAMP } else { RED };
    g.put(
        view.at(u + 21, v + 4, 18),
        depth(u + 21, v + 4) + 1,
        kind::TOP,
        18,
        Texel { albedo: mast, emit: ramp(mast).hot },
    );
}

/// The piers, and every ship still in the harbour at `now`.
pub fn draw(g: &mut Gbuf, view: &View, ships: &[Ship], now: u64) {
    let (bx, by) = block_origin(HARBOUR_BLOCK);
    let (u0, v0) = (bx as i64 * TILE, by as i64 * TILE);
    let side = PLOTS as i64 * TILE;
    for p in 0..PIERS {
        let v = v0 + 12 + p * side / PIERS;
        let pier = Block { u0, v0: v, u1: u0 + side * 2 / 3, v1: v + 5, z0: 0, z1: 3 };
        block(g, view, pier, &mut |f, a, _| match f {
            Face::Top if a % 12 == 0 => Texel { albedo: LAMP, emit: scale(LAMP, 120) },
            Face::Top => Texel { albedo: mix(SLATE, STEEL, 80), emit: 0 },
            _ => Texel { albedo: mix(VOID, SLATE, 120), emit: 0 },
        });
    }
    for (i, ship) in ships.iter().enumerate().rev() {
        let age = now.saturating_sub(ship.t_ms);
        let out = age.saturating_sub(DOCKED_MS) as i64 * SAIL / 1000;
        let berth = i as i64 % PIERS;
        let (u, v) = (u0 + 8 + (i as i64 / PIERS) * 30 + out, v0 + 19 + berth * side / PIERS);
        if u + 26 < u0 + side + TILE {
            hull(g, view, (u, v), ship, scramble(i as u32, ship.t_ms as u32, 3));
        }
    }
}
