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
//! The ground the city stands on: each block a slab of stone with its
//! top at street level, a curb round its plots, parcels in two tones, the
//! the water of harbour, the plazas' paving, lane marks on the roads and a
//! street lamp at every crossing.

use super::building::scramble;
use super::facade::Blank;
use super::frame::Frame;
use super::iso::Camera;
use super::light::{face, LEFT, RIGHT};
use super::palette::*;
use super::prism::{diamond, prism, Prism};
use crate::world::layout::{block_origin, AGORA_BLOCK, BLOCK, HALL_BLOCK, HARBOUR_BLOCK, PLOTS};

/// A diamond `n` tiles on a side whose north corner is tile (tx, ty),
/// raised `lift` pixels.
pub fn tiles(f: &mut Frame, cam: &Camera, (tx, ty): (i32, i32), n: i32, lift: i32, c: u32) {
    let (x, y) = cam.corner(tx, ty);
    diamond(f, x, y + n * cam.hw / 2 - lift, n * cam.hw, c);
}

/// The depth of the slab below the street, in pixels.
pub fn slab_depth(cam: &Camera) -> i32 {
    (cam.hw * 3 / 2).max(2)
}

pub fn block(f: &mut Frame, cam: &Camera, b: u32) {
    let (bx, by) = block_origin(b);
    let (cx, cy) = cam.corner(bx, by);
    let depth = slab_depth(cam);
    let a = BLOCK * cam.hw;
    let slab = Prism {
        cx,
        cy: cy + a / 2 + depth,
        a,
        h: depth,
        top: ROAD,
        left: face(STONE, LEFT),
        right: face(STONE, RIGHT),
    };
    prism(f, &slab, &Blank);
    tiles(f, cam, (bx, by), PLOTS, 0, CURB);
    match b {
        HARBOUR_BLOCK => super::water::water(f, cam, bx, by),
        HALL_BLOCK | AGORA_BLOCK => paving(f, cam, bx, by),
        _ => parcels(f, cam, bx, by, b),
    }
    if cam.hw >= 8 {
        lane_marks(f, cam, bx, by);
    }
}

/// Plots of earth, a pixel inside the curb, with a few parcels a shade
/// lighter so the ground reads as land rather than paint.
fn parcels(f: &mut Frame, cam: &Camera, bx: i32, by: i32, b: u32) {
    tiles(f, cam, (bx, by), PLOTS, 0, GROUND);
    for ty in 0..PLOTS {
        for tx in 0..PLOTS {
            if scramble(b, (tx * PLOTS + ty) as u32, 29).is_multiple_of(4) {
                let (x, y) = cam.centre(bx + tx, by + ty);
                diamond(f, x, y, cam.hw, GROUND_ALT);
            }
        }
    }
}

/// Stone paving in a chequer of two tones.
fn paving(f: &mut Frame, cam: &Camera, bx: i32, by: i32) {
    for ty in 0..PLOTS {
        for tx in 0..PLOTS {
            let c = if (tx + ty) % 2 == 0 { PLAZA } else { PLAZA_ALT };
            let (x, y) = cam.centre(bx + tx, by + ty);
            diamond(f, x, y, cam.hw - 1, c);
        }
    }
}

/// A dash down the middle of each road tile round the two near of the block
/// sides.
fn lane_marks(f: &mut Frame, cam: &Camera, bx: i32, by: i32) {
    let q = cam.hw / 4;
    for i in 0..PLOTS {
        let (x, y) = cam.centre(bx + PLOTS, by + i);
        for s in -q..q {
            f.blend(x - s, y + s / 2, LANE, 150);
        }
        let (x, y) = cam.centre(bx + i, by + PLOTS);
        for s in -q..q {
            f.blend(x + s, y + s / 2, LANE, 150);
        }
    }
}

/// The lamp at the near crossing of the block: a pool of warm light on the
/// street, a pole, and the glow of the lamp.
pub fn lamp(f: &mut Frame, cam: &Camera, b: u32) {
    let (bx, by) = block_origin(b);
    let (x, y) = cam.corner(bx + BLOCK, by + BLOCK);
    let y = y - cam.hw / 2;
    f.glow(x, y, cam.hw * 2, LAMP, 70, 128);
    let pole = cam.hw * 3 / 2;
    f.vspan(x, y - pole, y, POLE);
    f.glow(x, y - pole, (cam.hw / 3).max(2), LAMP, 230, 256);
}
