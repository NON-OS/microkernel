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

//! The surface a screen paints into: its pixels, its stride in words, and
//! where everything on it goes.

use super::layout::Layout;
use super::spots::{Press, Spot, Spots};

pub struct Canvas<'a> {
    pub buf: &'a mut [u32],
    pub spx: usize,
    pub l: Layout,
    /// Where the frame notes what can be pressed, for a screen that takes it.
    pub spots: Option<&'a Spots>,
}

impl<'a> Canvas<'a> {
    pub fn new(buf: &'a mut [u32], spx: usize, l: Layout) -> Self {
        Self { buf, spx, l, spots: None }
    }

    /// Note that a press on the rectangle stands for `press`.
    pub fn spot(&self, (x, y, w, h): (u32, u32, u32, u32), press: Press) {
        if let Some(spots) = self.spots {
            spots.add(Spot { x, y, w, h, press });
        }
    }

    /// Every pixel of the rectangle that is on the canvas, in one colour.
    pub fn fill(&mut self, x: u32, y: u32, w: u32, h: u32, argb: u32) {
        let (x1, y1) = ((x + w).min(self.l.width), (y + h).min(self.l.height));
        for row in y..y1 {
            let at = row as usize * self.spx;
            if let Some(px) = self.buf.get_mut(at + x.min(x1) as usize..at + x1 as usize) {
                px.fill(argb);
            }
        }
    }
}
