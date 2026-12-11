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
//! A whole frame of the city at a moment, in passes: the sky; the stone
//! slabs back to front; the street lamps' pools; every shadow on the ground;
//! then buildings and landmarks from the back of the scene to the front;
//! the brownout over all of it when the plant is maxed; the sparks last.

use alloc::vec::Vec;

use super::frame::Frame;
use super::iso::Camera;
use super::plant::BROWNOUT;
use super::{agora, building, hall, harbour, kernel, plant, plinth, shadow, sky};
use crate::world::layout::{
    block_origin, AGORA_BLOCK, FIRST_DISTRICT, HALL_BLOCK, HARBOUR_BLOCK, KERNEL_BLOCK,
    PLANT_BLOCK, PLOTS,
};
use crate::world::City;

/// What the city keeps of its light in a brownout, of 256.
pub const BROWNOUT_LIGHT: u32 = 150;
/// The haze over the farthest buildings, of 256.
const HAZE_FAR: i32 = 90;
const LANDMARKS: [u32; 5] = [HALL_BLOCK, PLANT_BLOCK, KERNEL_BLOCK, HARBOUR_BLOCK, AGORA_BLOCK];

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

/// The blocks the city covers, landmarks included.
pub fn blocks(city: &City) -> u32 {
    city.next_block.max(FIRST_DISTRICT)
}

/// Draws `city` as it stands at `now` (the replay clock, in log time) and
/// returns the camera it used, for whatever is drawn over it. Decoration
/// moves with `now` too, as a replay draws it.
pub fn render(city: &City, now: u64, f: &mut Frame) -> Camera {
    render_with(city, now, now, f)
}

/// As `render`, with decoration (smoke, steam, a climbing figure) drawn at
/// `deco`, a clock of its own: what the records say is drawn at `now`, and
/// nothing decorative moves with it. A `deco` that stands still draws a city
/// in which nothing moves but what the records changed.
pub fn render_with(city: &City, now: u64, deco: u64, f: &mut Frame) -> Camera {
    let cam = Camera::fit(blocks(city), f.width(), f.height());
    backdrop(f, &cam, blocks(city));
    objects(city, (now, deco), f, &cam);
    cam
}

/// What depends only on the frame size and the blocks: the sky, the
/// slabs back to front, and the lamps' pools.
pub fn backdrop(f: &mut Frame, cam: &Camera, blocks: u32) {
    sky::sky(f);
    let mut order: Vec<u32> = (0..blocks).collect();
    order.sort_by_key(|b| (block_origin(*b).0 + block_origin(*b).1, *b));
    order.iter().for_each(|b| plinth::block(f, cam, *b));
    order.iter().for_each(|b| plinth::lamp(f, cam, *b));
}

/// Everything the records put on the backdrop: shadows, then buildings and
/// landmarks back to front, the brownout, the sparks.
pub fn objects(city: &City, (now, deco): (u64, u64), f: &mut Frame, cam: &Camera) {
    let cam = *cam;
    for id in 0..city.buildings.len() {
        let (cx, cy, a) = building::base(&cam, city, id);
        shadow::cast(f, cx, cy, a, building::shown(&cam, &city.buildings[id], now));
    }
    hall::shadows(f, &cam);
    plant::shadows(f, &cam);
    let mut items: Vec<Item> = LANDMARKS
        .into_iter()
        .map(Item::Landmark)
        .chain((0..city.buildings.len()).map(Item::Building))
        .collect();
    items.sort_by_key(|i| (depth(city, *i), *i));
    let near = items.last().map_or(0, |i| depth(city, *i));
    let far = items.first().map_or(0, |i| depth(city, *i));
    let brownout = city.power.load_permille >= BROWNOUT;
    let light = if brownout { 190 } else { 256 };
    for item in items {
        match item {
            Item::Landmark(HALL_BLOCK) => hall::draw(f, &cam, city),
            Item::Landmark(PLANT_BLOCK) => plant::draw(f, &cam, city, deco),
            Item::Landmark(KERNEL_BLOCK) => kernel::draw(f, &cam, city, now),
            Item::Landmark(HARBOUR_BLOCK) => harbour::draw(f, &cam, city, now),
            Item::Landmark(_) => agora::draw(f, &cam, city, now),
            Item::Building(i) => {
                let haze = ((near - depth(city, item)) * HAZE_FAR / (near - far).max(1)) as u32;
                building::draw(f, &cam, city, i, (now, deco), (light, haze))
            }
        }
    }
    if brownout {
        f.dim(BROWNOUT_LIGHT);
    }
    kernel::sparks(f, &cam, city, now);
}
