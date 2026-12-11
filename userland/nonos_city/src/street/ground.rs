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
//! The ground: each block a slab of road with its plots raised a curb above
//! it, earth for districts, paving for the plazas, water at the harbour;
//! and a lamp at every crossing throwing its light on the street.

use super::camera::Camera;
use super::draw::quad;
use super::glow::{pool, project_glow};
use super::place::TILE;
use super::surface::Flat;
use super::target::Target;
use super::trig::{v3, V3};
use crate::render::palette::*;
use crate::world::layout::{block_origin, AGORA_BLOCK, BLOCK, HALL_BLOCK, HARBOUR_BLOCK, PLOTS};

/// A flat rectangle on the ground from `a` to `b`, `y` up.
fn ground(t: &mut Target, cam: &Camera, a: (i64, i64), b: (i64, i64), y: i64, c: u32) {
    let k = [v3(a.0, y, a.1), v3(b.0, y, a.1), v3(b.0, y, b.1), v3(a.0, y, b.1)];
    quad(t, cam, k, [(0, 0); 4], &Flat(c));
}

/// Block `b` ground: its pavement, its plots, raised, as a plaza, water
/// or, past the last district, an empty lot, and its lamp posts.
pub fn block(t: &mut Target, cam: &Camera, b: u32, built: bool) {
    let (bx, by) = block_origin(b);
    let (x0, z0) = (bx as i64 * TILE, by as i64 * TILE);
    let side = BLOCK as i64 * TILE;
    let plots = PLOTS as i64 * TILE;
    let (c, edge) = match b {
        HARBOUR_BLOCK => (WATER, -30),
        HALL_BLOCK | AGORA_BLOCK => (PLAZA, 24),
        _ if built => (GROUND, 24),
        _ => (GROUND_ALT, 12),
    };
    if b != HARBOUR_BLOCK {
        super::paving::paving(t, cam, (x0, z0), plots, side - plots);
    }
    ground(t, cam, (x0 + 40, z0 + 40), (x0 + plots - 40, z0 + plots - 40), edge, c);
    for at in lamps(b) {
        let post = super::draw::OBox { base: at, hx: 18, hz: 18, h: 900, yaw: 0 };
        let dark = Flat(POLE);
        super::draw::obox(t, cam, &post, [&dark, &dark, &dark, &dark], &dark);
    }
}

/// Where block `b` street lamps stand: at its corner on the pavement and
/// half way along each side that faces a road.
fn lamps(b: u32) -> [V3; 3] {
    let (bx, by) = block_origin(b);
    let (x0, z0) = (bx as i64 * TILE, by as i64 * TILE);
    let plots = PLOTS as i64 * TILE;
    let kerb = plots + super::paving::PAVEMENT / 2;
    [(kerb, kerb), (kerb, plots / 2), (plots / 2, kerb)].map(|(dx, dz)| v3(x0 + dx, 0, z0 + dz))
}

/// Block `b` lamps lit, and the pools of light at their feet: drawn once
/// everything solid is, so the light falls only on what is there.
pub fn lights(t: &mut Target, cam: &Camera, b: u32) {
    for at in lamps(b) {
        project_glow(t, cam, at.plus(v3(0, 900, 0)), 120, LAMP, 240);
        pool(t, cam, at, 900, LAMP, 85);
    }
}
