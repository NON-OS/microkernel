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
//! Name tags: where each agent near the camera shows its head on the
//! screen, for the display to label with who it is and what it writes. A
//! tag is kept only where the depth buffer says the head is in sight, so
//! no name shows through a wall.

use super::avatar::HEIGHT;
use super::camera::{Camera, NEAR};
use super::target::IZ_ONE;
use super::trig::v3;
use super::walk::where_is;
use crate::world::City;

use alloc::vec::Vec;

/// How far over the head of a person their tag floats, clear of the marker.
const ABOVE: i64 = 230;

/// How far from the camera an agent is tagged, in world units.
pub const TAG_REACH: i64 = 9000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tag {
    /// Where the tag stands on the screen, in pixels: its foot, over the
    /// marker above the head.
    pub x: i32,
    pub y: i32,
    /// Which agent, by its place in the list of the city.
    pub agent: usize,
    /// How far it is, so the nearest can be drawn last, on top.
    pub dist: i64,
}

/// The tags of agents in sight at `now`, farthest first, read against the
/// `depth` the street frame was drawn with, `width` words a row.
pub fn tags(city: &City, cam: &Camera, now: u64, depth: &[u32], width: i32) -> Vec<Tag> {
    let height = depth.len() as i32 / width.max(1);
    let mut out: Vec<Tag> = city
        .agents
        .iter()
        .enumerate()
        .filter_map(|(i, a)| {
            let (at, _, _) = where_is(city, a, now);
            let head = cam.view(at.plus(v3(0, HEIGHT - 40, 0)));
            let d = at.minus(cam.eye);
            let dist = d.x.abs() + d.z.abs();
            if head.z < NEAR || dist > TAG_REACH {
                return None;
            }
            let (sx, sy, z) = cam.project(head);
            let (x, y) = ((sx >> 4) as i32, (sy >> 4) as i32);
            // The tag floats over the marker, read from where the head is.
            let over = cam.project(cam.view(at.plus(v3(0, HEIGHT + ABOVE, 0)))).1;
            if x < 0 || y < 0 || x >= width || y >= height {
                return None;
            }
            // In sight when nothing nearer than the front of the head
            // stands at its middle.
            let front = (IZ_ONE / (z - 60).max(NEAR)) as u32;
            (depth[(y * width + x) as usize] <= front).then_some(Tag {
                x,
                y: (over >> 4) as i32,
                agent: i,
                dist,
            })
        })
        .collect();
    out.sort_unstable_by_key(|t| -t.dist);
    out
}
