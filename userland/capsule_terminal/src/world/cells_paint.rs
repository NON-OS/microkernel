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

//! The world cells onto the window, a box of them at a time: the
//! the pixels of the picture, two to a cell, and the odd glyph over them.

use nonos_app_skeleton::PaintBuffer;

use super::World;
use crate::paint::metrics::Metrics;
use crate::paint::vt::cell::glyph;

impl World {
    /// The cells in the box `x0, y0, x1, y1` (exclusive) of a grid `cols`
    /// wide: each its two square pixels of the picture, and any glyph over
    /// them in its own colour. Each half of a row of cells is one scanline,
    /// filled once and copied down the height of the half, rather than a
    /// rectangle a cell: tens of thousands of fills a frame become a few
    /// hundred copies.
    pub(super) fn draw_cells(
        &self,
        fb: &mut PaintBuffer,
        m: &Metrics,
        cols: usize,
        b: (usize, usize, usize, usize),
    ) {
        let (x0, y0, x1, y1) = b;
        let (stride, adv, half) = (fb.stride_words as usize, m.adv as usize, m.lh / 2);
        let left = (x0 * adv).min(fb.width as usize);
        let right = (x1 * adv).min(fb.width as usize);
        let mut span = alloc::vec![0u32; right - left];
        for y in y0..y1 {
            let row = self.cells.get(y * cols..(y + 1) * cols).unwrap_or(&[]);
            let cells = || row.iter().enumerate().take(x1).skip(x0);
            for (part, top, h) in
                [(0, y as u32 * m.lh, half), (1, y as u32 * m.lh + half, m.lh - half)]
            {
                for (x, c) in cells() {
                    let at = (x * adv).clamp(left, right) - left;
                    let rgb = c.px[part];
                    let argb = 0xff00_0000 | u32::from_be_bytes([0, rgb[0], rgb[1], rgb[2]]);
                    let end = (at + adv).min(span.len());
                    span[at..end].fill(argb);
                }
                for line in top..(top + h).min(fb.height) {
                    let start = line as usize * stride + left;
                    if let Some(dst) = fb.pixels.get_mut(start..start + span.len()) {
                        dst.copy_from_slice(&span);
                    }
                }
            }
            for (x, c) in cells().filter(|(_, c)| c.ch != b' ') {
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
