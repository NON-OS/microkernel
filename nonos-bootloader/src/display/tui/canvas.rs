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

//! Where the art screens draw: a band of whole rows of the display, blended
//! in place. A screen draws itself over every band in turn and each keeps
//! only its rows, so one frame needs no second framebuffer.

use alloc::vec::Vec;

/// A colour and how much of it covers what lies beneath, 0 to 255.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Paint {
    pub rgb: u32,
    pub a: u32,
}

/// `over` on `under` at `a` of 255, channel by channel, rounded.
pub fn blend(under: u32, over: u32, a: u32) -> u32 {
    let ch = |shift: u32| {
        let (u, o) = (under >> shift & 0xFF, over >> shift & 0xFF);
        ((u * (255 - a) + o * a + 127) / 255) << shift
    };
    0xFF00_0000 | ch(16) | ch(8) | ch(0)
}

/// Rows `y0..y0 + h` of a display `w` wide.
pub struct Canvas<'a> {
    pub w: i32,
    pub y0: i32,
    pub h: i32,
    px: &'a mut [u32],
    /// The coverage of the shape being filled, kept between shapes.
    pub(super) cover: Vec<f32>,
    /// Every text drawn, for the host tests of layout and contrast.
    #[cfg(test)]
    pub texts: Vec<Said>,
}

/// A text as it was drawn: its box, size, paint and words.
#[cfg(test)]
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Said {
    /// Left, top, right, bottom.
    pub at: (i32, i32, i32, i32),
    pub px: i32,
    pub paint: Paint,
    pub text: Vec<u8>,
}

impl<'a> Canvas<'a> {
    pub fn new(w: usize, y0: usize, px: &'a mut [u32]) -> Canvas<'a> {
        let h = px.len() / w.max(1);
        Canvas {
            w: w as i32,
            y0: y0 as i32,
            h: h as i32,
            px,
            cover: Vec::new(),
            #[cfg(test)]
            texts: Vec::new(),
        }
    }

    /// Pixels `x0..x1` of row `y`, clipped; empty outside the band.
    pub fn row(&mut self, x0: i32, x1: i32, y: i32) -> &mut [u32] {
        let (x0, x1) = (x0.clamp(0, self.w), x1.clamp(0, self.w));
        if y < self.y0 || y >= self.y0 + self.h || x0 >= x1 {
            return &mut [];
        }
        let at = ((y - self.y0) * self.w) as usize;
        &mut self.px[at + x0 as usize..at + x1 as usize]
    }

    pub fn rect(&mut self, (x, y, w, h): (i32, i32, i32, i32), p: Paint) {
        for row in y.max(self.y0)..(y + h).min(self.y0 + self.h) {
            for px in self.row(x, x + w, row) {
                *px = blend(*px, p.rgb, p.a);
            }
        }
    }

    /// The outline of a box, `t` thick, inside its edge.
    pub fn frame(&mut self, (x, y, w, h): (i32, i32, i32, i32), t: i32, p: Paint) {
        self.rect((x, y, w, t), p);
        self.rect((x, y + h - t, w, t), p);
        self.rect((x, y + t, t, h - 2 * t), p);
        self.rect((x + w - t, y + t, t, h - 2 * t), p);
    }
}
