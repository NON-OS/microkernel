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
//! Whole rows at once: a blend across a span, a layer copied under the
//! frame, and the brownout dimming of everything.

use super::frame::{shade, Frame};

impl Frame<'_> {
    /// Blends `c` at `alpha` of 256 over row `y` from `x0` up to `x1`, the
    /// source share worked out once for the whole span.
    pub fn blend_span(&mut self, y: i32, x0: i32, x1: i32, c: u32, alpha: u32) {
        if y < 0 || y >= self.h {
            return;
        }
        let (a, b) = (x0.max(0), x1.min(self.w));
        if a >= b {
            return;
        }
        let k = alpha.min(256);
        let (inv, src_rb, src_g) = (256 - k, (c & 0x00FF_00FF) * k, (c & 0x0000_FF00) * k);
        let row = y as usize * self.stride;
        for p in self.px[row + a as usize..row + b as usize].iter_mut() {
            let rb = ((*p & 0x00FF_00FF) * inv + src_rb) >> 8;
            let g = ((*p & 0x0000_FF00) * inv + src_g) >> 8;
            *p = 0xFF00_0000 | (rb & 0x00FF_00FF) | (g & 0x0000_FF00);
        }
    }

    /// Copies `rows`, packed `width` to a row, over the frame.
    pub fn copy_rows(&mut self, rows: &[u32]) {
        let w = self.w as usize;
        for (y, src) in rows.chunks_exact(w.max(1)).take(self.h as usize).enumerate() {
            self.px[y * self.stride..y * self.stride + w].copy_from_slice(src);
        }
    }

    /// Scales every pixel by `num` of 256: the city in a brownout.
    pub fn dim(&mut self, num: u32) {
        for y in 0..self.h as usize {
            let row = &mut self.px[y * self.stride..y * self.stride + self.w as usize];
            row.iter_mut().for_each(|p| *p = shade(*p, num));
        }
    }
}
