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
//! Where each agent is in the street at a moment, from the records alone:
//! an agent sent to a file walks the road grid from where it was to the
//! the door of the file in WALK_MS, then works there; one with no file waits by the
//! town hall. The roads run along every eighth tile, so a route goes down
//! to the nearest road, along it, up the road nearest the door, and in.

use super::avatar::Pose;
use super::place::{building_base, crossing, TILE};
use super::trig::{v3, TURN, V3};
use crate::world::layout::HALL_BLOCK;
use crate::world::{Agent, City};

pub const WALK_MS: u64 = 3000;

/// Where an agent stands at `building` door, or by the hall without one.
pub fn spot(city: &City, building: Option<usize>, id: u16) -> V3 {
    let lane = (id as i64 % 5 - 2) * 140;
    match building {
        Some(b) => {
            let (at, half) = building_base(city, b);
            at.plus(v3(lane, 0, half + 160))
        }
        None => crossing(HALL_BLOCK).plus(v3(lane * 3, 0, -(id as i64 / 5) * 260 - 900)),
    }
}

/// The road line nearest `w` along one axis: roads are tile 7 of every 8.
fn road(w: i64) -> i64 {
    let k = (w - 7 * TILE - TILE / 2).div_euclid(8 * TILE);
    let (a, b) = ((k * 8 + 7) * TILE + TILE / 2, (k * 8 + 15) * TILE + TILE / 2);
    if w - a <= b - w {
        a
    } else {
        b
    }
}

pub fn route(a: V3, b: V3) -> [V3; 6] {
    let (r1, c, r2) = (road(a.z), road(b.x), road(b.z));
    [a, v3(a.x, 0, r1), v3(c, 0, r1), v3(c, 0, r2), v3(b.x, 0, r2), b]
}

/// The heading of a step along (dx, dz): south is 0, east a quarter turn.
pub fn heading(dx: i64, dz: i64) -> i32 {
    match (dx.signum(), dz.signum()) {
        (1, _) => TURN / 4,
        (-1, _) => 3 * TURN / 4,
        (_, -1) => TURN / 2,
        _ => 0,
    }
}

/// The point `f` of `of` along `path`, and the heading there.
fn along(path: &[V3; 6], f: i64, of: i64) -> (V3, i32) {
    let len = |a: V3, b: V3| (b.x - a.x).abs() + (b.z - a.z).abs();
    let total: i64 = path.windows(2).map(|w| len(w[0], w[1])).sum();
    let mut left = total * f / of.max(1);
    for w in path.windows(2) {
        let l = len(w[0], w[1]);
        if left <= l && l > 0 {
            let at = w[0].plus(w[1].minus(w[0]).scale(left, l));
            return (at, heading(w[1].x - w[0].x, w[1].z - w[0].z));
        }
        left -= l;
    }
    (path[5], TURN / 2)
}

/// Where `a` is at `now`, which way it faces, and what it is doing.
pub fn where_is(city: &City, a: &Agent, now: u64) -> (V3, i32, Pose) {
    let to = spot(city, a.building, a.id);
    let since = now.saturating_sub(a.moved_ms);
    if since < WALK_MS && !a.halted {
        let path = route(spot(city, a.from, a.id), to);
        let (at, yaw) = along(&path, since as i64, WALK_MS as i64);
        return (at, yaw, Pose::Walking);
    }
    let pose = if a.building.is_some() && !a.halted { Pose::Working } else { Pose::Standing };
    (to, TURN / 2, pose)
}
