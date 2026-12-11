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

//! The zero of the NØNOS mark, filled from the kit path (nonos-brand-spec,
//! logo.rs) at the size a screen class asks for, cropped to the zero. The
//! mark is never a bitmap in the atlas: every size comes from the vector.

use alloc::vec;
use alloc::vec::Vec;

use super::style::class;
use nonos_brand_spec::logo::{HEIGHT, PATH, WIDTH};
use nonos_brand_spec::path::Edges;

/// The bounds of the zero inside the kit view box.
const LEFT: f32 = 130.0;
const TOP: f32 = 147.0;
const RIGHT: f32 = 319.05;
const BOTTOM: f32 = 352.48;

/// The height of the zero for each screen class.
const PX: [u32; 4] = [64, 96, 132, 190];

/// The zero as coverage, 0 to 255, `w` by `h`.
pub struct Zero {
    pub w: u32,
    pub h: u32,
    pub cov: Vec<u8>,
}

impl Zero {
    pub fn at(&self, x: u32, y: u32) -> u32 {
        self.cov.get((y * self.w + x) as usize).copied().unwrap_or(0) as u32
    }
}

/// The width and height of the zero at this screen class.
pub fn zero_size() -> (u32, u32) {
    let h = PX[class().min(3)];
    (((RIGHT - LEFT) / (BOTTOM - TOP) * h as f32 + 0.5) as u32, h)
}

/// The zero at this screen class.
pub fn zero() -> Zero {
    let (w, h) = zero_size();
    let scale = h as f32 / (BOTTOM - TOP);
    let (bw, bh) = ((WIDTH * scale) as usize + 1, (HEIGHT * scale) as usize + 1);
    let mut whole = vec![0u8; bw * bh];
    Edges::of(PATH, 1, 16).fill(WIDTH, HEIGHT, bw, bh, &mut whole);
    let (x0, y0) = ((LEFT * scale) as usize, (TOP * scale) as usize);
    let mut cov = vec![0u8; (w * h) as usize];
    for y in 0..h as usize {
        for x in 0..w as usize {
            let (sx, sy) = (x0 + x, y0 + y);
            if sx < bw && sy < bh {
                cov[y * w as usize + x] = whole[sy * bw + sx];
            }
        }
    }
    Zero { w, h, cov }
}
