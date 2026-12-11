// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! An approximation of the slashed zero for the 3D scene, which extrudes it:
//! an elliptical ring and a slash with flat ends,
//! corner to corner, in a box 1024 units square. A pixel is shaded by its
//! signed distance to the shape, computed in fixed point, so the mark is
//! sharp at any height from a 16 pixel icon to a 5K title screen, and the
//! same distance gives the glow around it.

use crate::mark_geometry::{ellipse, segment};

/// Units per side of the box the mark is drawn in.
pub const BOX: i64 = 1024;
/// The ring: its centre, its radii to the middle of the stroke, the stroke.
pub const RING_RX: i64 = 360;
pub const RING_RY: i64 = 410;
pub const RING_STROKE: i64 = 118;
/// The slash: from top right to bottom left, its full width.
pub const SLASH_FROM: (i64, i64) = (912, 60);
pub const SLASH_TO: (i64, i64) = (112, 964);
pub const SLASH_STROKE: i64 = 112;

/// The mark at a height in pixels; it is as wide as it is tall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    size: u32,
}

impl Mark {
    pub fn new(size_px: u32) -> Mark {
        Mark { size: size_px.max(1) }
    }

    pub fn size(self) -> u32 {
        self.size
    }

    /// Signed distance from the centre of pixel (x, y) to the edge of the
    /// mark, in 256ths of a pixel: negative inside.
    pub fn distance(self, x: u32, y: u32) -> i64 {
        let s = self.size as i64;
        /* The pixel centre in 256ths of a box unit. */
        let ux = (x as i64 * 256 + 128) * BOX / s;
        let uy = (y as i64 * 256 + 128) * BOX / s;
        let c = BOX / 2 * 256;
        let ring = ellipse(ux - c, uy - c, RING_RX * 256, RING_RY * 256).abs() - RING_STROKE * 128;
        let (a, b) = (SLASH_FROM, SLASH_TO);
        let slash =
            segment(ux, uy, (a.0 * 256, a.1 * 256), (b.0 * 256, b.1 * 256), SLASH_STROKE * 128);
        ring.min(slash) * s / BOX
    }

    /// How much of pixel (x, y) the mark covers, 0 to 255.
    pub fn coverage(self, x: u32, y: u32) -> u8 {
        (128 - self.distance(x, y)).clamp(0, 255) as u8
    }

    /// The glow at pixel (x, y), 0 to 255: full on the mark, falling off as
    /// the square of the distance over `reach` pixels.
    pub fn glow(self, x: u32, y: u32, reach: u32) -> u8 {
        let d = self.distance(x, y).max(0);
        let r = reach.max(1) as i64 * 256;
        if d >= r {
            return 0;
        }
        let f = (r - d) * 255 / r;
        (f * f / 255) as u8
    }
}
