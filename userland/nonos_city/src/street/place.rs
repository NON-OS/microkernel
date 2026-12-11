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
//! Where the tiles of the map stand in the world of the street: a tile is TILE units
//! on a side, x east and z south, so the street view and the map agree on
//! every plot, road and landmark.

use super::trig::{v3, V3};
use crate::render::building::scramble;
use crate::world::layout::block_origin;
use crate::world::City;

/// The side of a tile in world units: about twenty metres at a person 1.8.
pub const TILE: i64 = 4096;

/// The middle of tile (tx, ty) on the ground.
pub fn tile_centre(tx: i32, ty: i32) -> V3 {
    v3(tx as i64 * TILE + TILE / 2, 0, ty as i64 * TILE + TILE / 2)
}

/// The middle of plot (px, py) of `block`.
pub fn plot_centre(block: u32, (px, py): (i32, i32)) -> V3 {
    let (bx, by) = block_origin(block);
    tile_centre(bx + px, by + py)
}

/// Building `id` footprint middle and half width, as the map draws it.
pub fn building_base(city: &City, id: usize) -> (V3, i64) {
    let b = &city.buildings[id];
    let at = plot_centre(city.districts[b.district].block, b.tile);
    let share = 60 + (scramble(id as u32, 77, 5) % 26) as i64;
    (at, TILE / 2 * share / 100)
}

/// The middle of the road ring of a block at its near crossing.
pub fn crossing(block: u32) -> V3 {
    let (bx, by) = block_origin(block);
    v3((bx as i64 + 8) * TILE - TILE / 2, 0, (by as i64 + 8) * TILE - TILE / 2)
}
