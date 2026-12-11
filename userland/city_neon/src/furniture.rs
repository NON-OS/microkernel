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
//! What stands in the street: vending machines at the edge of the plots
//! that face a street, lit while the grid holds; and steam vents in the
//! asphalt that breathe with the load of the machine, a puff for each quarter
//! of it begun, and none with no load. Every light and every puff has its cause.

use nonos_city::render::building::scramble;
use nonos_city::world::layout::{BLOCK, PLOTS};

use super::gbuf::{Gbuf, Texel};
use super::ground::street;
use super::iso::{View, TILE};
use super::lamps::BROWNOUT;
use super::palette::*;
use super::prism::{block, flat, Block, Face};

/// A vending machine on plot (tx, ty), if one stands there: on the edge
/// that faces the street, its corner in units.
pub fn vendor_at(tx: i64, ty: i64) -> Option<(i64, i64)> {
    let b = BLOCK as i64;
    let (lx, ly) = (tx.rem_euclid(b), ty.rem_euclid(b));
    let pick = scramble(tx as u32, ty as u32, 31);
    let edge = lx == PLOTS as i64 - 1 || ly == PLOTS as i64 - 1;
    (edge && !street(tx, ty) && pick.is_multiple_of(4)).then(|| {
        let along = 2 + (pick % 9) as i64;
        if lx == PLOTS as i64 - 1 {
            (tx * TILE + TILE - 3, ty * TILE + along)
        } else {
            (tx * TILE + along, ty * TILE + TILE - 3)
        }
    })
}

fn vendor(g: &mut Gbuf, view: &View, (u, v): (i64, i64), on: bool) {
    let b = Block { u0: u, v0: v, u1: u + 2, v1: v + 3, z0: 0, z1: 8 };
    block(g, view, b, &mut |f, a, up| {
        let panel = (1..7).contains(&up) && a >= 0;
        match f {
            Face::Top => Texel { albedo: SLATE, emit: 0 },
            _ if panel && on => {
                let c = if up % 3 == 0 { CYAN } else { mix(CYAN, INK, 90) };
                Texel { albedo: c, emit: scale(ramp(CYAN).core, 170 + (up as u32 % 2) * 60) }
            }
            _ => Texel { albedo: mix(STEEL, VOID, 60), emit: 0 },
        }
    });
}

/// A steam vent on street tile (tx, ty), if one is there: its corner.
pub fn vent_at(tx: i64, ty: i64) -> Option<(i64, i64)> {
    let junction =
        tx.rem_euclid(BLOCK as i64) == PLOTS as i64 && ty.rem_euclid(BLOCK as i64) == PLOTS as i64;
    let pick = scramble(tx as u32, ty as u32, 47);
    (street(tx, ty) && !junction && pick.is_multiple_of(5))
        .then(|| (tx * TILE + 3 + (pick % 4) as i64, ty * TILE + 3 + (pick >> 4) as i64 % 4))
}

fn vent(g: &mut Gbuf, view: &View, (u, v): (i64, i64), load: u16, deco: u64) {
    let grate = Block { u0: u, v0: v, u1: u + 4, v1: v + 4, z0: 0, z1: 0 };
    flat(g, view, grate, super::gbuf::kind::STREET, &mut |a, b| Texel {
        albedo: if (a + b) % 2 == 0 { VOID } else { SLATE },
        emit: 0,
    });
    let puffs = (load as u64 * 4).div_ceil(1000);
    for k in 0..puffs {
        let age = ((deco / 45 + k * 11) as i64 + u * 7 + v).rem_euclid(36) as u64;
        let (x, y) = view.at(u + 2, v + 2, age as i64);
        let r = 1 + age as i64 / 9;
        let k_light = (36 - age as u32) * 3;
        for dx in -r..=r {
            for dy in -r..=r {
                if dx * dx + dy * dy <= r * r {
                    g.shine((x + dx, y + dy), scale(MIST, k_light));
                }
            }
        }
    }
}

/// Every vending machine and vent on `tiles`.
pub fn furniture(g: &mut Gbuf, view: &View, tiles: &[(i64, i64)], load: u16, deco: u64) {
    for &(tx, ty) in tiles {
        if let Some(at) = vendor_at(tx, ty) {
            vendor(g, view, at, load < BROWNOUT);
        }
        if let Some(at) = vent_at(tx, ty) {
            vent(g, view, at, load, deco);
        }
    }
}
