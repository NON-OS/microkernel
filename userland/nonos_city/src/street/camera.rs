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
//! The street camera: where the eye stands, which way it looks (yaw about
//! the vertical, a downward pitch), and how a world point lands on
//! the screen. View space has x right, y up, z ahead.

use super::trig::{cos, sin, v3, ONE, V3};

/// The nearest a point may be and still be drawn, in world units.
pub const NEAR: i64 = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Camera {
    pub eye: V3,
    pub yaw: i32,
    pub pitch: i32,
    /// Focal length in pixels, from the width of the frame.
    pub focal: i64,
    pub cx: i64,
    pub cy: i64,
}

impl Camera {
    pub fn new(eye: V3, yaw: i32, pitch: i32, w: i32, h: i32) -> Camera {
        Camera {
            eye,
            yaw,
            pitch,
            focal: w as i64 * 62 / 100,
            cx: w as i64 / 2,
            cy: h as i64 * 45 / 100,
        }
    }

    /// A world point in view space.
    pub fn view(&self, p: V3) -> V3 {
        let d = p.minus(self.eye);
        let (s, c) = (sin(self.yaw), cos(self.yaw));
        // Facing (s, c) on the ground, the right hand points (-c, s).
        let x = (d.z * s - d.x * c) / ONE;
        let z0 = (d.x * s + d.z * c) / ONE;
        // A positive pitch looks down: what is ahead rises on the screen.
        let (ps, pc) = (sin(self.pitch), cos(self.pitch));
        let y = (d.y * pc + z0 * ps) / ONE;
        let z = (z0 * pc - d.y * ps) / ONE;
        v3(x, y, z)
    }

    /// A view-space point on the screen, in sixteenths of a pixel, and its
    /// depth.
    pub fn project(&self, v: V3) -> (i64, i64, i64) {
        let z = v.z.max(NEAR);
        ((self.cx * 16) + v.x * self.focal * 16 / z, (self.cy * 16) - v.y * self.focal * 16 / z, z)
    }

    /// The direction the camera faces along the ground, a unit of ONE.
    pub fn ahead(&self) -> (i64, i64) {
        (sin(self.yaw), cos(self.yaw))
    }
}
