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
//! A whole street frame: the night sky, the blocks within reach, every
//! tower and landmark, every agent where the records put it, and the
//! the figure of the owner, seen from behind and above it.

use super::avatar::{self, Person, Pose};
use super::camera::Camera;
use super::place::{building_base, TILE};
use super::target::Target;
use super::trig::{cos, sin, v3, ONE, V3};
use super::{ground, landmarks, tower, walk};
use crate::render::frame::Frame;
use crate::render::material::HAZE;
use crate::render::palette::{agent, ROAD};
use crate::render::scene::blocks;
use crate::world::layout::block_origin;
use crate::world::City;
use nonos_eventlog::Role;

use alloc::vec::Vec;

/// How far the street view draws, in world units.
pub const REACH: i64 = 30 * TILE;
/// Where the camera rides behind the owner: back, up, and its pitch.
pub const BACK: i64 = 1500;
pub const UP: i64 = 700;
pub const PITCH: i32 = 90;
/// How far over the owner head the camera rides at its nearest.
pub const EYES: i64 = 60;

/// The owner walking the street: where they stand and which way they face.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Walker {
    pub at: V3,
    pub yaw: i32,
    /// Whether their last step went anywhere, so they are drawn striding.
    pub moving: bool,
}

impl Walker {
    pub fn new(at: V3, yaw: i32) -> Walker {
        Walker { at, yaw, moving: false }
    }
}

/// The camera riding behind `w`. Where a wall stands behind them it comes
/// in only as far as the space is clear, and drops toward their eyes as it
/// does, so in an alley too narrow to stand back in the view is nearly
/// their own and never from inside a wall.
pub fn camera(city: &City, w: &Walker, width: i32, height: i32) -> Camera {
    let back = super::stride::boom(city, w, BACK);
    let (s, c) = (sin(w.yaw), cos(w.yaw));
    let up = avatar::HEIGHT + EYES + (UP - EYES) * back / BACK;
    let eye = w.at.plus(v3(-s * back / ONE, up, -c * back / ONE));
    Camera::new(eye, w.yaw, PITCH + ((BACK - back) * 40 / BACK) as i32, width, height)
}

/// Whether something within `r` of `p` on the ground can be in sight:
/// within reach, and inside the camera sideways field of view, which
/// height does not change.
fn seen(cam: &Camera, p: V3, r: i64) -> bool {
    let d = p.minus(cam.eye);
    let v = cam.view(p);
    d.x.abs() + d.z.abs() < REACH + r && v.z > -r && v.x.abs() <= (v.z + r) * cam.cx / cam.focal + r
}

/// Draws the street at `now` as `owner` sees it; `depth` holds a word per
/// pixel. Returns the camera used.
pub fn render_street(
    city: &City,
    now: u64,
    owner: &Walker,
    f: &mut Frame,
    depth: &mut [u32],
) -> Camera {
    let cam = camera(city, owner, f.width(), f.height());
    crate::render::sky::sky(f);
    let mut t = Target::new(f, depth, HAZE);
    super::road::road(&mut t, &cam, ROAD);
    // Nearest first, so what is hidden fails the depth test before its
    // surface is worked out; light last, so it falls only on what is there.
    let pose = if owner.moving { Pose::Walking } else { Pose::Standing };
    let me = Person { at: owner.at, yaw: owner.yaw, colour: 0xFFE8_E4F0, builder: false, pose };
    avatar::draw(&mut t, &cam, &me, now);
    for a in &city.agents {
        let (at, yaw, pose) = walk::where_is(city, a, now);
        if seen(&cam, at, 300) {
            let p = Person { at, yaw, colour: agent(a.id), builder: a.role == Role::Builder, pose };
            avatar::draw(&mut t, &cam, &p, now);
        }
    }
    landmarks::solids(&mut t, &cam, city);
    let mut towers: Vec<(i64, usize)> = (0..city.buildings.len())
        .filter_map(|id| {
            let (at, half) = building_base(city, id);
            let d = at.minus(cam.eye);
            seen(&cam, at, half * 3 / 2).then_some((d.x.abs() + d.z.abs(), id))
        })
        .collect();
    towers.sort_unstable();
    for (_, id) in towers {
        tower::draw(&mut t, &cam, city, id, now, 256);
    }
    let near: Vec<u32> = (0..blocks(city))
        .filter(|&b| {
            let (bx, by) = block_origin(b);
            seen(&cam, v3((bx as i64 + 4) * TILE, 0, (by as i64 + 4) * TILE), 6 * TILE)
        })
        .collect();
    for &b in &near {
        ground::block(&mut t, &cam, b);
    }
    landmarks::lights(&mut t, &cam, city);
    for &b in &near {
        ground::lights(&mut t, &cam, b);
    }
    cam
}
