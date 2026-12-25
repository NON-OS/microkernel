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

//! The picture as square pixels, two to a character cell (the upper and
//! the lower), and drawing the art into it.

use alloc::vec::Vec;

use crate::colour::scale;
use crate::npx::Image;
pub use crate::pen::{Pen, PLAIN};

pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[u8; 3]>,
}

impl Canvas {
    pub fn new(w: usize, h: usize) -> Canvas {
        Canvas { w, h, px: alloc::vec![[0; 3]; w * h] }
    }

    /// The pixel at (x, y), if it is on the canvas, `k` of 256 toward `c`.
    pub fn blend(&mut self, x: i64, y: i64, c: [u8; 3], k: u16) {
        if (0..self.w as i64).contains(&x) && (0..self.h as i64).contains(&y) {
            let i = y as usize * self.w + x as usize;
            self.px[i] = crate::colour::mix(self.px[i], c, k);
        }
    }

    pub fn dot(&mut self, x: i64, y: i64, c: [u8; 3]) {
        self.blend(x, y, c, 256);
    }

    /// Draw `img`'s frame with its top left at `(x, y)`; `lit(x, y)`, in the
    /// image's own pixels, says whether that pixel is lit or its unlit twin.
    pub fn draw(
        &mut self,
        img: &Image,
        (x, y): (i64, i64),
        pen: Pen,
        lit: impl Fn(usize, usize) -> bool,
    ) {
        let fw = img.fw() as i64;
        let (x0, x1) = (x.max(0), (x + fw).min(self.w as i64));
        let (y0, y1) = (y.max(0), (y + img.h as i64).min(self.h as i64));
        for sy in y0..y1 {
            let iy = (sy - y) as usize;
            let row = img.row(pen.frame, iy);
            if row.is_empty() {
                continue;
            }
            for sx in x0..x1 {
                let ix = if pen.flip { fw - 1 - (sx - x) } else { sx - x } as usize;
                let i = row[ix];
                if i == 0 {
                    continue;
                }
                let c = img.colour(i, lit(pen.frame * fw as usize + ix, iy));
                self.px[sy as usize * self.w + sx as usize] = scale(c, pen.bright);
            }
        }
    }
}
