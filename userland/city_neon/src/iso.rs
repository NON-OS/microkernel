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
//! The isometric view (art bible, section 6): 2:1, a ground tile 32 by
//! 16 pixels. The world is measured in units, 16 to a tile along each of
//! its two ground axes, u running down to the right and v down to the left,
//! and z in pixels up. The depth of a point is how far down the screen its foot
//! stands: larger is nearer the eye.

/// Units to a tile, along u and along v.
pub const TILE: i64 = 16;

/// Where the origin of the world lands on the frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct View {
    pub ox: i64,
    pub oy: i64,
}

impl View {
    /// The pixel of world point (u, v) at height z.
    pub fn at(&self, u: i64, v: i64, z: i64) -> (i64, i64) {
        (u - v + self.ox, (u + v).div_euclid(2) - z + self.oy)
    }

    /// A view with world point (u, v) at frame pixel (x, y).
    pub fn centred(u: i64, v: i64, (x, y): (i64, i64)) -> View {
        View { ox: x - (u - v), oy: y - (u + v).div_euclid(2) }
    }
}

/// The depth of a ground position.
pub fn depth(u: i64, v: i64) -> i32 {
    ((u + v) * 2) as i32
}

impl View {
    /// Every ground tile whose diamond can touch a `w` by `h` frame, or
    /// stand under something rising up to `tall` pixels into it.
    pub fn tiles(&self, w: i64, h: i64, tall: i64) -> impl Iterator<Item = (i64, i64)> {
        // x = (tx - ty) * TILE + ox, y = (tx + ty) * TILE / 2 + oy.
        let d0 = (-2 * TILE - self.ox).div_euclid(TILE);
        let d1 = (w + 2 * TILE - self.ox).div_euclid(TILE);
        let s0 = (-2 * TILE - self.oy).div_euclid(TILE / 2);
        let s1 = (h + tall + 2 * TILE - self.oy).div_euclid(TILE / 2);
        (s0..=s1).flat_map(move |s| {
            (d0..=d1)
                .filter(move |d| (s + d).rem_euclid(2) == 0)
                .map(move |d| ((s + d) / 2, (s - d) / 2))
        })
    }
}
