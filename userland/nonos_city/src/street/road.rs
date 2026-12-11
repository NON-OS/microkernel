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
//! The road surface under the whole city, drawn as the plane it is rather
//! than as faces: each screen row below the horizon meets the ground at one
//! distance, so the row is one colour seen through one depth of fog. It
//! stands behind everything drawn on it, so it needs no depth of its own.

use super::camera::Camera;
use super::target::{Target, IZ_ONE};
use super::trig::{cos, sin, ONE};

/// Where row `y` ray meets the ground, as view depth, or None above the
/// horizon. With `d` the height of the row over the middle of the screen in pixels,
/// the ground point ahead at `z0` solves d/f = view y / view z.
pub fn depth_of_row(cam: &Camera, y: i64) -> Option<i64> {
    let h = cam.eye.y.max(1);
    let (ps, pc) = (sin(cam.pitch), cos(cam.pitch));
    let d = cam.cy - y;
    let den = ps * cam.focal - d * pc;
    if den <= 0 {
        return None;
    }
    let z0 = h * (pc * cam.focal + d * ps) / den;
    let z = (z0 * pc + h * ps) / ONE;
    (z0 > 0 && z > 0).then_some(z)
}

pub fn road(t: &mut Target, cam: &Camera, c: u32) {
    for y in 0..t.height() {
        if let Some(z) = depth_of_row(cam, y as i64) {
            t.row(y, c, IZ_ONE / z);
        }
    }
}
