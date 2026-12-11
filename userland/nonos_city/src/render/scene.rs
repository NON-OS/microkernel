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
//! A whole frame of the city at a moment: sky, ground, then every building
//! and landmark from the back of the scene to the front, the brownout over
//! all of it when the plant is maxed, and the sparks above everything.

use alloc::vec::Vec;

use super::frame::{shade, Frame};
use super::iso::Camera;
use super::palette::WINDOW_LIT;
use super::plant::BROWNOUT;
use super::{agora, building, ground, hall, harbour, kernel, plant};
use crate::world::layout::{
    block_origin, AGORA_BLOCK, FIRST_DISTRICT, HALL_BLOCK, HARBOUR_BLOCK, KERNEL_BLOCK,
    PLANT_BLOCK, PLOTS,
};
use crate::world::City;

/// What the city keeps of its light in a brownout, of 256.
pub const BROWNOUT_LIGHT: u32 = 150;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Item {
    Landmark(u32),
    Building(usize),
}

/// Back to front: a larger x + y is nearer the viewer.
fn depth(city: &City, item: Item) -> i32 {
    match item {
        Item::Landmark(block) => {
            let (bx, by) = block_origin(block);
            bx + by + PLOTS
        }
        Item::Building(i) => {
            let b = &city.buildings[i];
            let (bx, by) = block_origin(city.districts[b.district].block);
            bx + by + b.tile.0 + b.tile.1
        }
    }
}

/// Draws `city` as it stands at `now` (the replay clock, in log time) and
/// returns the camera it used, for whatever is drawn over it.
pub fn render(city: &City, now: u64, f: &mut Frame) -> Camera {
    let blocks = city.next_block.max(FIRST_DISTRICT);
    let cam = Camera::fit(blocks, f.width(), f.height());
    ground::sky(f);
    ground::ground(f, &cam, blocks);
    let mut items: Vec<Item> = [HALL_BLOCK, PLANT_BLOCK, KERNEL_BLOCK, HARBOUR_BLOCK, AGORA_BLOCK]
        .into_iter()
        .map(Item::Landmark)
        .chain((0..city.buildings.len()).map(Item::Building))
        .collect();
    items.sort_by_key(|i| (depth(city, *i), *i));
    let brownout = city.power.load_permille >= BROWNOUT;
    let lit = if brownout { shade(WINDOW_LIT, 200) } else { WINDOW_LIT };
    for item in items {
        match item {
            Item::Landmark(HALL_BLOCK) => hall::draw(f, &cam, city, now),
            Item::Landmark(PLANT_BLOCK) => plant::draw(f, &cam, city, now),
            Item::Landmark(KERNEL_BLOCK) => kernel::draw(f, &cam, city, now),
            Item::Landmark(HARBOUR_BLOCK) => harbour::draw(f, &cam, city, now),
            Item::Landmark(_) => agora::draw(f, &cam, city, now),
            Item::Building(i) => building::draw(f, &cam, city, i, now, lit),
        }
    }
    if brownout {
        f.dim(BROWNOUT_LIGHT);
    }
    kernel::sparks(f, &cam, city, now);
    cam
}
