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
//! 16 pixels at full size. The world is measured in units, 16 to a tile
//! along each of its two ground axes, u running down to the right and v
//! down to the left, and z in pixels up. The view can stand back by
//! halves, `out` of them, so the whole city fits on screen: at `out` n a
//! pixel spans 2^n of those of the full-size picture. The depth of a point is how far
//! down the screen its foot stands: larger is nearer the eye.

/// Units to a tile, along u and along v, and the farthest the view stands
/// back.
pub const TILE: i64 = 16;
pub const FARTHEST: u32 = 5;

/// Where the origin of the world lands on the frame, and how far back the view
/// stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct View {
    pub ox: i64,
    pub oy: i64,
    pub out: u32,
}

impl View {
    /// World units a pixel spans along a row.
    pub fn step(&self) -> i64 {
        1 << self.out
    }

    /// The pixel of world point (u, v) at height z.
    pub fn at(&self, u: i64, v: i64, z: i64) -> (i64, i64) {
        let k = self.step();
        ((u - v).div_euclid(k) + self.ox, ((u + v).div_euclid(2) - z).div_euclid(k) + self.oy)
    }

    /// A view `out` halves back with world point (u, v) at frame pixel
    /// (x, y).
    pub fn centred(u: i64, v: i64, (x, y): (i64, i64), out: u32) -> View {
        let k = 1i64 << out.min(FARTHEST);
        View {
            ox: x - (u - v).div_euclid(k),
            oy: y - (u + v).div_euclid(2).div_euclid(k),
            out: out.min(FARTHEST),
        }
    }

    /// Every ground tile whose diamond can touch a `w` by `h` frame, or
    /// stand under something rising up to `tall` pixels into it.
    pub fn tiles(&self, w: i64, h: i64, tall: i64) -> impl Iterator<Item = (i64, i64)> {
        self.rows(w, h, tall).flat_map(|(s, d0, d1)| {
            (d0..=d1)
                .filter(move |d| (s + d).rem_euclid(2) == 0)
                .map(move |d| ((s + d) / 2, (s - d) / 2))
        })
    }

    /// The rows of `tiles`: each s with the first and last d it is read
    /// over; a tile is a d of the parity of s.
    pub fn rows(&self, w: i64, h: i64, tall: i64) -> impl Iterator<Item = (i64, i64, i64)> {
        // In full-size pixels: x = (tx - ty) * TILE, y = (tx + ty) * TILE / 2.
        let k = self.step();
        let (x0, x1) = ((-2 - self.ox) * k - 2 * TILE, (w + 2 - self.ox) * k + 2 * TILE);
        let (y0, y1) = ((-2 - self.oy) * k - 2 * TILE, (h + 2 - self.oy) * k + tall + 2 * TILE);
        let (d0, d1) = (x0.div_euclid(TILE), x1.div_euclid(TILE));
        let (s0, s1) = (y0.div_euclid(TILE / 2), y1.div_euclid(TILE / 2));
        (s0..=s1).map(move |s| (s, d0, d1))
    }
}

/// The depth of a ground position.
pub fn depth(u: i64, v: i64) -> i32 {
    ((u + v) * 2) as i32
}
