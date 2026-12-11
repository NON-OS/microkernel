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
//! A whole street frame: the night sky, the road, every landmark, tower
//! and block in sight, the owner and every agent where the records put
//! them, and the lights of the city over it all, seen from behind the
//! owner.

use super::camera::Camera;
use super::place::{building_base, TILE};
use super::rig::{camera, Walker};
use super::target::Target;
use super::trig::{v3, V3};
use super::{ground, landmarks, people, tower};
use crate::render::frame::Frame;
use crate::render::material::HAZE;
use crate::render::palette::ROAD;
use crate::render::scene::blocks;
use crate::world::layout::block_origin;
use crate::world::City;

use alloc::vec::Vec;

/// How far the street view draws, in world units.
pub const REACH: i64 = 30 * TILE;
/// Blocks past the last district drawn as lit streets and empty lots, so
/// the city does not end at a void: two more rings of the spiral.
pub const FRINGE: u32 = 56;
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
    // Solids nearest first, so what they hide fails the depth test before
    // its surface is worked out; then shadows on the ground, the people
    // over them, and light last, so it falls only on what is there.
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
    let near: Vec<u32> = (0..blocks(city) + FRINGE)
        .filter(|&b| {
            let (bx, by) = block_origin(b);
            seen(&cam, v3((bx as i64 + 4) * TILE, 0, (by as i64 + 4) * TILE), 6 * TILE)
        })
        .collect();
    for &b in &near {
        ground::block(&mut t, &cam, b, b < blocks(city));
    }
    let all = people::everyone(city, owner, &cam, now, |at| seen(&cam, at, 300));
    people::draw(&mut t, &cam, &all, now);
    landmarks::lights(&mut t, &cam, city);
    for &b in &near {
        ground::lights(&mut t, &cam, b);
    }
    people::glows(&mut t, &cam, &all);
    cam
}
