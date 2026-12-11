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
//! The radar: the street around the owner as a small round map that turns
//! with them, so up is always the way they face. Towers, landmarks and
//! agents become dots at their place on it; the display draws them.

use super::place::{building_base, plot_centre};
use super::rig::Walker;
use super::trig::{cos, sin, ONE, V3};
use super::walk::where_is;
use crate::world::layout::{HALL_BLOCK, HARBOUR_BLOCK, PLANT_BLOCK};
use crate::world::City;

use alloc::vec::Vec;

/// World units a radar pixel.
pub const SCALE: i64 = 420;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blip {
    /// A tower, by the block of its district.
    Tower {
        block: u32,
    },
    Hall,
    Plant,
    Harbour,
    /// An agent, by its place in the list of the city.
    Agent {
        index: usize,
    },
}

/// A dot on the radar, in pixels from its middle; negative y is ahead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dot {
    pub x: i32,
    pub y: i32,
    pub blip: Blip,
}

/// Where `p` shows on the radar of `owner`: to their right as x, behind
/// them as y.
pub fn place(owner: &Walker, p: V3) -> (i32, i32) {
    let d = p.minus(owner.at);
    let (s, c) = (sin(owner.yaw), cos(owner.yaw));
    let right = (d.z * s - d.x * c) / ONE;
    let ahead = (d.x * s + d.z * c) / ONE;
    ((right / SCALE) as i32, (-ahead / SCALE) as i32)
}

/// Every dot within `radius` pixels at `now`: towers first, then the
/// landmarks, then the agents, which are drawn over the rest.
pub fn radar(city: &City, owner: &Walker, now: u64, radius: i32) -> Vec<Dot> {
    let inside = |(x, y): (i32, i32)| x * x + y * y <= radius * radius;
    let mut dots = Vec::new();
    let mut put = |p: V3, blip: Blip| {
        let at = place(owner, p);
        if inside(at) {
            dots.push(Dot { x: at.0, y: at.1, blip });
        }
    };
    for (id, b) in city.buildings.iter().enumerate() {
        put(building_base(city, id).0, Blip::Tower { block: city.districts[b.district].block });
    }
    put(plot_centre(HALL_BLOCK, (3, 3)), Blip::Hall);
    put(plot_centre(PLANT_BLOCK, (3, 3)), Blip::Plant);
    put(plot_centre(HARBOUR_BLOCK, (3, 3)), Blip::Harbour);
    for (index, a) in city.agents.iter().enumerate() {
        put(where_is(city, a, now).0, Blip::Agent { index });
    }
    dots
}

/// Where north lies on the rim of a radar `radius` pixels across.
pub fn north(owner: &Walker, radius: i32) -> (i32, i32) {
    let (s, c) = (sin(owner.yaw), cos(owner.yaw));
    ((-(radius as i64) * s / ONE) as i32, (radius as i64 * c / ONE) as i32)
}
