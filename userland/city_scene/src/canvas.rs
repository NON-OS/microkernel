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
//! The picture in the pixels of the street, before it is scaled up to the
//! screen, and drawing the art into it: a frame of an image, turned to
//! face either way, its first palette colours given by the caller (an
//! agent jacket, trousers and hair), its windows lit or dark; and light
//! added over what is there.

use alloc::vec::Vec;
use nonos_scene::npx::Image;

use super::present::{add, rgb};

pub struct Canvas {
    pub w: usize,
    pub h: usize,
    /// 0xFFRRGGBB, row by row.
    pub px: Vec<u32>,
}

/// How a frame of an image is drawn.
#[derive(Debug, Clone, Copy)]
pub struct Pen<'a> {
    pub frame: usize,
    /// Facing west: the image drawn mirrored.
    pub flip: bool,
    /// Colours for the first palette entries of the image, in order.
    pub dress: &'a [u32],
}

pub const PLAIN: Pen<'static> = Pen { frame: 0, flip: false, dress: &[] };

impl Canvas {
    pub fn new(w: usize, h: usize) -> Canvas {
        Canvas { w, h, px: alloc::vec![0xFF00_0000; w * h] }
    }

    /// Draws `img` frame with its top left at (x, y); `lit(x, y)`, in the
    /// the pixels of image, says whether that pixel is lit or its unlit twin.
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
            let row = sy as usize * self.w;
            for sx in x0..x1 {
                let ix = if pen.flip { fw - 1 - (sx - x) } else { sx - x } as usize;
                let i = img.at(pen.frame, ix, iy);
                if i == 0 {
                    continue;
                }
                self.px[row + sx as usize] = match pen.dress.get(i as usize - 1) {
                    Some(&c) => c,
                    None => rgb(img.colour(i, lit(ix, iy))),
                };
            }
        }
    }

    /// Light of colour `c` added in a round glow `r` pixels across about
    /// (cx, cy), `k` of 256 at its middle and falling to nothing at its rim.
    pub fn glow(&mut self, (cx, cy): (i64, i64), r: i64, c: u32, k: u32) {
        let r = r.max(1);
        for y in (cy - r).max(0)..(cy + r + 1).min(self.h as i64) {
            for x in (cx - r).max(0)..(cx + r + 1).min(self.w as i64) {
                let d = (x - cx) * (x - cx) + (y - cy) * (y - cy);
                if d < r * r {
                    let fall = ((r * r - d) * 256 / (r * r)) as u32;
                    let i = y as usize * self.w + x as usize;
                    self.px[i] = add(self.px[i], c, k * fall * fall / 65536);
                }
            }
        }
    }

    /// A rectangle of `c` from (x, y), `w` by `h`, cut to the canvas.
    pub fn fill(&mut self, (x, y): (i64, i64), (w, h): (i64, i64), c: u32) {
        for sy in y.max(0)..(y + h).min(self.h as i64) {
            for sx in x.max(0)..(x + w).min(self.w as i64) {
                self.px[sy as usize * self.w + sx as usize] = c;
            }
        }
    }
}
