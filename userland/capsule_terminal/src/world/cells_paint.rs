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

//! The world's cells onto the window, a box of them at a time.

use nonos_app_skeleton::PaintBuffer;

use super::World;
use crate::paint::metrics::Metrics;
use crate::paint::vt::cell::glyph;

impl World {
    /// The cells in the box `x0, y0, x1, y1` (exclusive), each in its own
    /// colour, of a grid `cols` wide; a blank cell draws nothing.
    pub(super) fn draw_cells(
        &self,
        fb: &mut PaintBuffer,
        m: &Metrics,
        cols: usize,
        b: (usize, usize, usize, usize),
    ) {
        let (x0, y0, x1, y1) = b;
        for y in y0..y1 {
            let row = self.cells.get(y * cols..(y + 1) * cols).unwrap_or(&[]);
            for (x, c) in row.iter().enumerate().take(x1).skip(x0) {
                if c.ch == b' ' {
                    continue;
                }
                let (px, py) = (x as u32 * m.adv, y as u32 * m.lh);
                let argb = 0xff00_0000 | u32::from_be_bytes([0, c.rgb[0], c.rgb[1], c.rgb[2]]);
                glyph(fb, px, py, c.ch as char, argb, m.px);
                if c.bold {
                    glyph(fb, px + 1, py, c.ch as char, argb, m.px);
                }
            }
        }
    }
}
