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

use super::buffer::PaintBuffer;

impl<'a> PaintBuffer<'a> {
    /* The rectangle is clipped to the surface once; each row is then one
    slice fill, cut short where the pixel buffer ends. */
    pub fn fill_rect(&mut self, x: u32, y: u32, w: u32, h: u32, argb: u32) {
        if w == 0 || h == 0 || x >= self.width || y >= self.height {
            return;
        }
        let stride = self.stride_words as usize;
        let cw = core::cmp::min(w, self.width - x) as usize;
        let ch = core::cmp::min(h, self.height - y);
        let (y0, y1) = super::clip::cut(y, y + ch);
        let len = self.pixels.len();
        for py in y0..y1 {
            let start = py as usize * stride + x as usize;
            if start >= len {
                break;
            }
            self.pixels[start..(start + cw).min(len)].fill(argb);
        }
    }
}
