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
//! The frame the city is drawn into: 32-bit ARGB pixels in rows of
//! `stride`, and the clipped spans everything else is built from.

pub struct Frame<'a> {
    pub(super) px: &'a mut [u32],
    pub(super) stride: usize,
    pub(super) w: i32,
    pub(super) h: i32,
}

/// Mixes `src` over `dst` with `alpha` of 256.
pub fn mix(dst: u32, src: u32, alpha: u32) -> u32 {
    let a = alpha.min(256);
    let inv = 256 - a;
    let rb = ((dst & 0x00FF_00FF) * inv + (src & 0x00FF_00FF) * a) >> 8;
    let g = ((dst & 0x0000_FF00) * inv + (src & 0x0000_FF00) * a) >> 8;
    0xFF00_0000 | (rb & 0x00FF_00FF) | (g & 0x0000_FF00)
}

/// `c` with each channel scaled by `num` of 256.
pub fn shade(c: u32, num: u32) -> u32 {
    mix(0xFF00_0000, c, num)
}

impl<'a> Frame<'a> {
    /// None when the pixels cannot hold `h` rows of `w`, `stride` apart. The
    /// last row ends at its width: the content area of a window, cut from a wider
    /// buffer, holds no pixels past it.
    pub fn new(px: &'a mut [u32], stride: usize, w: u32, h: u32) -> Option<Frame<'a>> {
        let need = match (h as usize).checked_sub(1) {
            Some(rows) => stride.checked_mul(rows)?.checked_add(w as usize)?,
            None => 0,
        };
        if (w as usize) > stride || px.len() < need {
            return None;
        }
        Some(Frame { px, stride, w: w as i32, h: h as i32 })
    }

    pub fn width(&self) -> i32 {
        self.w
    }

    pub fn height(&self) -> i32 {
        self.h
    }

    /// The pixel at (x, y), or None off the frame.
    pub fn get(&self, x: i32, y: i32) -> Option<u32> {
        let inside = x >= 0 && y >= 0 && x < self.w && y < self.h;
        inside.then(|| self.px[y as usize * self.stride + x as usize])
    }

    /// Row `y` pixels, `y` within the frame.
    pub fn row_mut(&mut self, y: i32) -> &mut [u32] {
        let at = y as usize * self.stride;
        &mut self.px[at..at + self.w as usize]
    }

    /// Fills the row `y` from `x0` up to, not including, `x1`.
    pub fn hspan(&mut self, y: i32, x0: i32, x1: i32, c: u32) {
        if y < 0 || y >= self.h {
            return;
        }
        let (a, b) = (x0.max(0), x1.min(self.w));
        if a < b {
            let row = y as usize * self.stride;
            self.px[row + a as usize..row + b as usize].fill(c);
        }
    }

    /// Fills the column `x` from `y0` up to, not including, `y1`.
    pub fn vspan(&mut self, x: i32, y0: i32, y1: i32, c: u32) {
        if x < 0 || x >= self.w {
            return;
        }
        for y in y0.max(0)..y1.min(self.h) {
            self.px[y as usize * self.stride + x as usize] = c;
        }
    }

    pub fn blend(&mut self, x: i32, y: i32, c: u32, alpha: u32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            let at = y as usize * self.stride + x as usize;
            self.px[at] = mix(self.px[at], c, alpha);
        }
    }

    pub fn put(&mut self, x: i32, y: i32, c: u32) {
        self.hspan(y, x, x + 1, c);
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        for row in y..y + h {
            self.hspan(row, x, x + w, c);
        }
    }
}
