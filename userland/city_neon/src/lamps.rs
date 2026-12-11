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
//! Street lamps (art bible, section 3): a lamp on the kerb every other
//! tile of street, powered by the plant of the city, so they burn while the
//! grid holds and flicker in a brownout when the load of the engine passes nine
//! tenths. Each throws a warm pool on the wet ground, which the street
//! then mirrors.

use nonos_city::render::building::scramble;
use nonos_city::world::layout::{BLOCK, PLOTS};

use super::gbuf::{kind, Gbuf, Texel};
use super::iso::{depth, View, TILE};
use super::palette::*;
use super::prism::{block, Block, Face};

/// The height of a pole, a pool reach in units, and the load a brownout
/// starts at, in thousandths.
pub const POLE: i64 = 14;
const REACH: i64 = 11;
pub const BROWNOUT: u16 = 900;

/// Where on street tile (tx, ty) a lamp stands, if one does.
pub fn lamp_at(tx: i64, ty: i64) -> Option<(i64, i64)> {
    let (lx, ly) = (tx.rem_euclid(BLOCK as i64), ty.rem_euclid(BLOCK as i64));
    let p = PLOTS as i64;
    match (lx == p, ly == p) {
        (true, false) if ty % 2 == 0 => Some((tx * TILE + 1, ty * TILE + TILE / 2)),
        (false, true) if tx % 2 == 0 => Some((tx * TILE + TILE / 2, ty * TILE + 1)),
        _ => None,
    }
}

/// How brightly the lamp at (u, v) burns at `deco` under `load`, of 256.
pub fn burn(u: i64, v: i64, load: u16, deco: u64) -> u32 {
    if load < BROWNOUT {
        return 256;
    }
    match scramble(u as u32, v as u32, (deco / 120) as u32) % 4 {
        0 => 20,
        1 => 140,
        _ => 220,
    }
}

/// The pole and its head.
pub fn pole(g: &mut Gbuf, view: &View, (u, v): (i64, i64), k: u32) {
    let b = Block { u0: u, v0: v, u1: u + 1, v1: v + 1, z0: 0, z1: POLE };
    block(g, view, b, &mut |f, _, up| match f {
        Face::Top => Texel { albedo: LAMP, emit: scale(ramp(LAMP).hot, k) },
        _ if up >= POLE - 1 => Texel { albedo: LAMP, emit: scale(LAMP, k) },
        _ => Texel { albedo: mix(VOID, SLATE, 120), emit: 0 },
    });
}

/// The pool of light round the foot of the lamp at (u, v), on the ground
/// only, never on what stands in front of it.
pub fn pool(g: &mut Gbuf, view: &View, (u, v): (i64, i64), k: u32) {
    let step = view.step() as usize;
    for du in (-REACH..=REACH).step_by(step) {
        for dv in (-REACH..=REACH).step_by(step) {
            let d = du * du + dv * dv;
            if d >= REACH * REACH {
                continue;
            }
            let (x, y) = view.at(u + du, v + dv, 0);
            if x < 0 || y < 0 || x >= g.w as i64 || y >= g.h as i64 {
                continue;
            }
            let i = y as usize * g.w + x as usize;
            let ground = matches!(g.kind[i], kind::STREET | kind::WALK);
            if ground && g.depth[i] <= depth(u + du, v + dv) + 1 {
                let fall = ((REACH * REACH - d) * 256 / (REACH * REACH)) as u32;
                g.shine((x, y), scale(LAMP, k * fall * fall / 65536 / 3));
            }
        }
    }
}

/// Every lamp on `tiles`: the poles, unless the view stands too far back to
/// show them, and then the pools, once everything solid is drawn.
pub fn street_lights(g: &mut Gbuf, view: &View, tiles: &[(i64, i64)], load: u16, deco: u64) {
    let lit: alloc::vec::Vec<((i64, i64), u32)> = tiles
        .iter()
        .filter_map(|&(tx, ty)| lamp_at(tx, ty))
        .map(|at| (at, burn(at.0, at.1, load, deco)))
        .collect();
    if view.out < 2 {
        lit.iter().for_each(|&(at, k)| pole(g, view, at, k));
    }
    lit.iter().for_each(|&(at, k)| pool(g, view, at, k));
}
