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
//! The five landmarks as Blueprint wireframes, each from its records: the
//! town hall with its pending suites, the plant of Tide with its load and the
//! turbines' recent waves, the keep of the kernel, the harbour with a hull per
//! finished build, and the Agora with a stall per peer met.

use super::super::frame::mix;
use super::super::iso::Camera;
use super::draw::prism;
use super::ink::*;
use crate::world::layout::{
    block_origin, AGORA_BLOCK, BLOCK, HALL_BLOCK, HARBOUR_BLOCK, KERNEL_BLOCK, PLANT_BLOCK,
};
use crate::world::City;

use super::super::frame::Frame;

/// The screen point of tile `(dx, dy)` within `block`, and a half width of
/// `tiles` tiles.
fn at(cam: &Camera, block: u32, (dx, dy): (i32, i32), tiles: i32) -> (i32, i32, i32) {
    let (bx, by) = block_origin(block);
    let (x, y) = cam.centre(bx + dx, by + dy);
    (x, y, cam.hw * tiles)
}

/// The hall: a wide hall and its tower, gold, lit brighter while suites
/// wait on the owner.
fn hall(f: &mut Frame, cam: &Camera, city: &City) {
    let waiting = !city.hall.pending.is_empty();
    let c = if waiting { AMBER } else { mix(INK, AMBER, 170) };
    let fp = cam.hw * 3 / 8;
    prism(f, at(cam, HALL_BLOCK, (BLOCK / 2, BLOCK / 2), 2), fp * 3, c);
    prism(f, at(cam, HALL_BLOCK, (BLOCK / 2 - 1, BLOCK / 2 - 1), 1), fp * 7, c);
}

/// The plant of Tide: two cooling towers as tall as the load, and a turbine
/// hall whose height counts the waves heard in the last stretch.
fn plant(f: &mut Frame, cam: &Camera, city: &City) {
    let fp = cam.hw * 3 / 8;
    let load = city.power.load_permille.min(1000) as i32;
    let c = if load >= 900 { RED } else { AMBER };
    for dx in [2, 5] {
        prism(f, at(cam, PLANT_BLOCK, (dx, 2), 1), fp * (2 + 8 * load / 1000), c);
    }
    let waves = city.power.tide.waves.min(16) as i32;
    prism(f, at(cam, PLANT_BLOCK, (4, 5), 2), fp * (1 + waves / 4), mix(INK, CYAN, 200));
}

fn kernel(f: &mut Frame, cam: &Camera) {
    let fp = cam.hw * 3 / 8;
    prism(f, at(cam, KERNEL_BLOCK, (BLOCK / 2, BLOCK / 2), 2), fp * 4, CYAN);
}

/// The harbour: a hull per recent build, cyan when it built and sealed,
/// red when it failed.
fn harbour(f: &mut Frame, cam: &Camera, city: &City) {
    let fp = cam.hw * 3 / 8;
    for (i, ship) in city.ships.iter().rev().take(BLOCK as usize - 2).enumerate() {
        let c = if !ship.ok {
            RED
        } else if ship.sealed {
            CYAN
        } else {
            MIST
        };
        prism(f, at(cam, HARBOUR_BLOCK, (1 + i as i32, BLOCK - 2), 1), fp, c);
    }
}

/// The Agora: a stall per peer met, round the square.
fn agora(f: &mut Frame, cam: &Camera, city: &City) {
    let fp = cam.hw * 3 / 8;
    let ring = [(1, 1), (3, 1), (5, 1), (6, 3), (6, 5), (4, 6), (2, 6), (1, 4)];
    for (i, tile) in ring.iter().take(city.agora.peers.len()).enumerate() {
        let c = if (i as u32) < city.agora.visits { MAGENTA } else { mix(INK, MAGENTA, 150) };
        prism(f, at(cam, AGORA_BLOCK, *tile, 1), fp, c);
    }
}

/// The landmark blocks, in the order of the model look.
pub const BLOCKS: [u32; 5] = [HALL_BLOCK, PLANT_BLOCK, KERNEL_BLOCK, HARBOUR_BLOCK, AGORA_BLOCK];

/// Draws the landmark on `block`.
pub fn draw(f: &mut Frame, cam: &Camera, city: &City, block: u32) {
    match block {
        HALL_BLOCK => hall(f, cam, city),
        PLANT_BLOCK => plant(f, cam, city),
        KERNEL_BLOCK => kernel(f, cam),
        HARBOUR_BLOCK => harbour(f, cam, city),
        _ => agora(f, cam, city),
    }
}
