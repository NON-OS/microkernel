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
//! Shadows the moon casts: the footprint of a box swept away from the light,
//! down and to the right on screen, as far as the box is tall, laid on the
//! ground before anything stands on it.

use super::frame::Frame;
use super::poly::fill_convex;

pub const SHADOW: u32 = 0xFF04_0610;
pub const SHADOW_ALPHA: u32 = 120;

/// The shadow of a box on a footprint of half width `a` at (cx, cy), `h`
/// pixels tall.
pub fn cast(f: &mut Frame, cx: i32, cy: i32, a: i32, h: i32) {
    let b = a / 2;
    let (vx, vy) = (h * 3 / 4, h * 3 / 8);
    let pts =
        [(cx - a, cy), (cx, cy - b), (cx + a + vx, cy + vy), (cx + vx, cy + b + vy), (cx, cy + b)];
    fill_convex(f, &pts, SHADOW, SHADOW_ALPHA);
}
