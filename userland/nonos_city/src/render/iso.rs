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
//! The isometric projection: tile (tx, ty) to screen, at a zoom chosen so
//! the whole city fits the frame.

use crate::world::layout::{block_origin, BLOCK};

/// Half the width of a tile in pixels, from the closest zoom to the farthest.
pub const ZOOMS: [i32; 12] = [24, 20, 18, 16, 14, 12, 10, 8, 6, 4, 3, 2];
/// Room left above the city for its tallest towers, in half-tile widths.
const HEADROOM: i32 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Camera {
    /// Half the width of a tile; half its height is half this.
    pub hw: i32,
    pub ox: i32,
    pub oy: i32,
}

impl Camera {
    /// The screen point of the corner of the tile grid (tx, ty).
    pub fn corner(&self, tx: i32, ty: i32) -> (i32, i32) {
        ((tx - ty) * self.hw + self.ox, (tx + ty) * self.hw / 2 + self.oy)
    }

    /// The screen point at the middle of tile (tx, ty).
    pub fn centre(&self, tx: i32, ty: i32) -> (i32, i32) {
        let (x, y) = self.corner(tx, ty);
        (x, y + self.hw / 2)
    }

    /// The closest zoom at which every block up to `blocks` fits a w by h
    /// frame, centred.
    pub fn fit(blocks: u32, w: i32, h: i32) -> Camera {
        let (mut x0, mut x1, mut y0, mut y1) = (i32::MAX, i32::MIN, i32::MAX, i32::MIN);
        for b in 0..blocks.max(1) {
            let (bx, by) = block_origin(b);
            for (tx, ty) in [(bx, by), (bx + BLOCK, by), (bx, by + BLOCK), (bx + BLOCK, by + BLOCK)]
            {
                x0 = x0.min(tx - ty);
                x1 = x1.max(tx - ty);
                y0 = y0.min(tx + ty);
                y1 = y1.max(tx + ty);
            }
        }
        let fits = |hw: i32| (x1 - x0) * hw <= w && (y1 - y0) * hw / 2 + HEADROOM * hw <= h;
        let hw = ZOOMS.iter().copied().find(|z| fits(*z)).unwrap_or(ZOOMS[ZOOMS.len() - 1]);
        let ox = (w - (x1 - x0) * hw) / 2 - x0 * hw;
        let oy = (h - (y1 - y0) * hw / 2 + HEADROOM * hw) / 2 - y0 * hw / 2;
        Camera { hw, ox, oy }
    }
}
