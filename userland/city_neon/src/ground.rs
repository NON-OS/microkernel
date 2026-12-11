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
//! The ground: the plots of every block paved, with a kerb at their edge, and
//! the street between blocks, dark wet asphalt with faint lane dashes and
//! puddles, which the wet pass makes mirror the light above it. The grid
//! is the city (`nonos_city::world::layout`): a block is a square of
//! plots with a street along two sides.

use nonos_city::render::building::scramble;
use nonos_city::world::layout::{BLOCK, PLOTS};

use super::chunks::key;
use super::gbuf::{kind, Gbuf, Texel};
use super::iso::{View, TILE};
use super::palette::*;
use super::prism::{flat, Block};

/// Whether ground tile (tx, ty) is street rather than a plot.
pub fn street(tx: i64, ty: i64) -> bool {
    let b = BLOCK as i64;
    tx.rem_euclid(b) == PLOTS as i64 || ty.rem_euclid(b) == PLOTS as i64
}

/// A street pixel at (u, v): asphalt with darker puddles, a dash down the
/// middle, a line along each kerb, and zebra crossings either side of every
/// junction.
fn asphalt(u: i64, v: i64) -> Texel {
    let g = scramble(u as u32, v as u32, 1);
    let (lu, lv) = (u.rem_euclid(TILE), v.rem_euclid(TILE));
    let b = BLOCK as i64;
    let (lx, ly) = (u.div_euclid(TILE).rem_euclid(b), v.div_euclid(TILE).rem_euclid(b));
    let p = PLOTS as i64;
    // Across the street, then along it, for a street running along v
    // (lx == p) or along u.
    let (across, along, at) = if lx == p { (lu, lv, ly) } else { (lv, lu, lx) };
    let junction = lx == p && ly == p;
    let zebra = !junction
        && ((at == p - 1 && (10..14).contains(&along)) || (at == 0 && (2..6).contains(&along)))
        && (2..14).contains(&across)
        && across % 3 < 2;
    let dash = !junction && across == TILE / 2 && along % 6 < 3;
    let kerb_line = !junction && (across == 2 || across == TILE - 3);
    let puddle = scramble((u / 5) as u32, (v / 5) as u32, 7).is_multiple_of(5);
    let mut c = mix(NIGHT, SLATE, 70 + g % 24);
    if puddle {
        c = mix(c, VOID, 120);
    }
    if zebra {
        c = mix(c, MIST, 170);
    } else if dash || kerb_line {
        c = mix(c, MIST, if dash { 110 } else { 70 });
    }
    Texel { albedo: c, emit: 0 }
}

/// A paving pixel at (u, v) of its tile, with a kerb round the tile.
fn paving(lu: i64, lv: i64, g: u32) -> Texel {
    let kerb = lu == 0 || lv == 0 || lu == TILE - 1 || lv == TILE - 1;
    let slab = lu % 4 == 0 || lv % 4 == 0;
    let c = match (kerb, slab) {
        (true, _) => mix(NIGHT, STEEL, 170),
        (false, true) => mix(NIGHT, SLATE, 90),
        _ => mix(NIGHT, SLATE, 110 + g % 16),
    };
    Texel { albedo: c, emit: 0 }
}

/// The ground of tile (tx, ty).
pub fn tile(g: &mut Gbuf, view: &View, (tx, ty): (i64, i64)) {
    let (u0, v0) = (tx * TILE, ty * TILE);
    let b = Block { u0, v0, u1: u0 + TILE, v1: v0 + TILE, z0: 0, z1: 0 };
    if street(tx, ty) {
        flat(g, view, b, kind::STREET, &mut |a, c| asphalt(u0 + a, v0 + c));
    } else {
        let grain = scramble(tx as u32, ty as u32, 5);
        flat(g, view, b, kind::WALK, &mut |a, c| paving(a, c, grain ^ (a * c) as u32));
    }
}

/// The ground under the view: every tile in `tiles` that can reach `g`
/// through `view`, the water of the harbour where it lies.
pub fn ground(g: &mut Gbuf, view: &View, tiles: &[(i64, i64)]) {
    let harbour = super::harbour::chunk();
    // A tile reaches at most the width of a tile from the pixel of its corner.
    let (reach, w, h) = (2 * TILE, g.w as i64, g.h as i64);
    let near = |&&(tx, ty): &&(i64, i64)| {
        let (x, y) = view.at(tx * TILE, ty * TILE, 0);
        x > -reach && y > -reach && x < w + reach && y < h + reach
    };
    for &t in tiles.iter().filter(near) {
        if key(t.0, t.1) == harbour && !street(t.0, t.1) {
            super::harbour::tile(g, view, t);
        } else {
            tile(g, view, t);
        }
    }
}
