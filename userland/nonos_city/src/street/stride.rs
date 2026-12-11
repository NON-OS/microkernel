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
//! The owner on foot: where they start, how a step and a turn move them,
//! and what stops them. Towers and the solid landmarks cannot be walked
//! into, and the camera behind them is drawn in rather than left inside a
//! wall.

use super::place::{building_base, crossing, plot_centre, TILE};
use super::scene::Walker;
use super::trig::{cos, sin, v3, ONE, TURN, V3};
use crate::world::layout::{HALL_BLOCK, PLANT_BLOCK};
use crate::world::City;

/// How far from a wall a body keeps.
pub const BODY: i64 = 120;

/// Where the owner first stands: on the crossing of the hall, facing the hall
/// and whoever waits there.
pub fn start() -> Walker {
    Walker::new(crossing(HALL_BLOCK).plus(v3(0, 0, 2400)), TURN / 2)
}

fn inside(p: V3, at: V3, half: i64) -> bool {
    (p.x - at.x).abs() < half + BODY && (p.z - at.z).abs() < half + BODY
}

/// Whether a body at `p` would stand in a tower or a solid landmark.
pub fn blocked(city: &City, p: V3) -> bool {
    let hall = plot_centre(HALL_BLOCK, (3, 3));
    if inside(p, hall, TILE * 5 / 4) {
        return true;
    }
    let plant = [(2, 4), (4, 2)].map(|q| plot_centre(PLANT_BLOCK, q));
    if plant.iter().any(|&c| inside(p, c, TILE * 2 / 5)) {
        return true;
    }
    (0..city.buildings.len()).any(|id| {
        let (at, half) = building_base(city, id);
        inside(p, at, half)
    })
}

/// The owner after turning by `turn` and stepping `ahead` world units; a
/// step into a wall slides along it, or stops.
pub fn step(city: &City, w: Walker, ahead: i64, turn: i32) -> Walker {
    let yaw = (w.yaw + turn).rem_euclid(TURN);
    let (dx, dz) = (sin(yaw) * ahead / ONE, cos(yaw) * ahead / ONE);
    let at = [v3(dx, 0, dz), v3(dx, 0, 0), v3(0, 0, dz)]
        .into_iter()
        .map(|d| w.at.plus(d))
        .find(|&p| !blocked(city, p))
        .unwrap_or(w.at);
    Walker { at, yaw, moving: at != w.at }
}

/// How far behind `w` the camera can ride, up to `back`, with nothing
/// solid between.
pub fn boom(city: &City, w: &Walker, back: i64) -> i64 {
    let (s, c) = (sin(w.yaw), cos(w.yaw));
    let mut d = 0;
    while d + 100 <= back
        && !blocked(city, w.at.plus(v3(-s * (d + 100) / ONE, 0, -c * (d + 100) / ONE)))
    {
        d += 100;
    }
    d
}
