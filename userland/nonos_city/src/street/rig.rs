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
//! The owner as the street sees them, and the camera that rides behind
//! them.

use super::avatar;
use super::camera::Camera;
use super::trig::{cos, sin, v3, ONE, V3};
use crate::world::City;

/// Where the camera rides behind the owner: back, up, and its pitch.
pub const BACK: i64 = 1800;
pub const UP: i64 = 500;
pub const PITCH: i32 = 150;
/// The coat of the owner: pale, so they stand apart from the colour of every agent.
pub const OWNER: u32 = 0xFFE8_E4F0;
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
