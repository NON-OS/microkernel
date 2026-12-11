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

//! The hex glyphs as distance fields, worked out once: sixteen grids of
//! 40 by 56 samples over the glyph box and a margin, read between samples
//! so the field stays smooth at any size and any softness.

use alloc::vec::Vec;

use crate::glyphs::distance;

pub const AW: usize = 40;
pub const AH: usize = 56;
/// The box the samples span, in glyph grid units: x from -1 to 9, y from
/// -1 to 13.
const X0: f32 = -1.0;
const Y0: f32 = -1.0;
const SPAN_X: f32 = 10.0;
const SPAN_Y: f32 = 14.0;

pub struct Atlas {
    d: Vec<f32>,
}

impl Atlas {
    pub fn build() -> Atlas {
        let mut d = Vec::with_capacity(16 * AW * AH);
        for n in 0..16u8 {
            for j in 0..AH {
                for i in 0..AW {
                    let x = X0 + SPAN_X * i as f32 / (AW - 1) as f32;
                    let y = Y0 + SPAN_Y * j as f32 / (AH - 1) as f32;
                    d.push(distance(n, x, y));
                }
            }
        }
        Atlas { d }
    }

    /// The distances as bytes, sixteenths of a grid unit, for the integer
    /// path: glyph by glyph, row by row.
    pub fn bytes(&self) -> Vec<u8> {
        self.d.iter().map(|&d| (d * 16.0).clamp(0.0, 255.0) as u8).collect()
    }

    /// Distance from (x, y), in glyph grid units, to the strokes of digit
    /// `n`; far outside the box, a large distance.
    pub fn distance(&self, n: u8, x: f32, y: f32) -> f32 {
        let fx = (x - X0) / SPAN_X * (AW - 1) as f32;
        let fy = (y - Y0) / SPAN_Y * (AH - 1) as f32;
        if fx < 0.0 || fy < 0.0 || fx >= (AW - 1) as f32 || fy >= (AH - 1) as f32 {
            return 9.0;
        }
        let (i, j) = (fx as usize, fy as usize);
        let (tx, ty) = (fx - i as f32, fy - j as f32);
        let base = (n as usize & 15) * AW * AH;
        let at = |i: usize, j: usize| self.d[base + j * AW + i];
        let top = at(i, j) + (at(i + 1, j) - at(i, j)) * tx;
        let bot = at(i, j + 1) + (at(i + 1, j + 1) - at(i, j + 1)) * tx;
        top + (bot - top) * ty
    }
}
