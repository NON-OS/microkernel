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

//! The player's shinobi: where it stands along the street, which way it
//! faces, and how far it has run, which picks its stride's frame, so its
//! feet keep pace with the ground at any frame rate.

use crate::street::CITY;

/// Running speed, pixels a second.
pub const SPEED: f32 = 64.0;
/// Pixels run for each of the eight frames of a stride.
pub const STEP: f32 = 7.0;
/// How close to the city's ends the figure can go.
pub(crate) const EDGE: f32 = 14.0;

pub struct Hero {
    pub x: f32,
    pub left: bool,
    pub moving: bool,
    pub stride: f32,
}

impl Hero {
    pub fn new(x: f32) -> Hero {
        Hero { x, left: false, moving: false, stride: 0.0 }
    }

    /// Run toward `dx` (-1 west to 1 east, 0 to stand) for `dt` seconds.
    /// True when the figure moved, turned or stopped.
    pub fn walk(&mut self, dx: f32, dt: f32) -> bool {
        let was = (self.x, self.left, self.moving);
        let d = if dx.is_nan() { 0.0 } else { dx.clamp(-1.0, 1.0) };
        self.moving = d != 0.0;
        if self.moving {
            self.left = d < 0.0;
            self.x = (self.x + d * SPEED * dt.max(0.0)).clamp(EDGE, CITY - EDGE);
            self.stride += (self.x - was.0).abs();
        }
        (self.x, self.left, self.moving) != was
    }
}
