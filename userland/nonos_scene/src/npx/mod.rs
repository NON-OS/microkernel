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

//! The baked art of the city (`art/city/baked/*.npx`, written by
//! the `art/city/draw_*.py` scripts): palette-indexed, run-length images, frames side by
//! side. Index 0 is clear; a palette entry is index - 1. An image may carry
//! the unlit twin of each colour, for the towers' windows. A map with no
//! palette (the towers' windows) holds numbers, not colours.

use alloc::vec::Vec;

mod read;

#[derive(Default)]
pub struct Image {
    pub w: usize,
    pub h: usize,
    pub frames: usize,
    pub pal: Vec<[u8; 3]>,
    /// For each palette index, the index of its unlit twin; empty if none.
    pub dark: Vec<u8>,
    pub idx: Vec<u8>,
}

/// Why bytes are not an image.
#[derive(Debug, PartialEq, Eq)]
pub enum Bad {
    Magic,
    Short,
    Size,
    Index,
}

impl Image {
    /// The width of one frame.
    pub fn fw(&self) -> usize {
        self.w / self.frames.max(1)
    }

    /// The index at (x, y) of `frame`, 0 off the image.
    pub fn at(&self, frame: usize, x: usize, y: usize) -> u8 {
        let fw = self.fw();
        if x >= fw || y >= self.h || frame >= self.frames {
            return 0;
        }
        self.idx[y * self.w + frame * fw + x]
    }

    /// Row `y` of `frame`, `fw()` indices long: `at(frame, x, y)` for each
    /// x on the frame. Empty off the image.
    pub fn row(&self, frame: usize, y: usize) -> &[u8] {
        let fw = self.fw();
        if y >= self.h || frame >= self.frames {
            return &[];
        }
        let at = y * self.w + frame * fw;
        &self.idx[at..at + fw]
    }

    /// The colour of index `i` (not 0), or its unlit twin.
    pub fn colour(&self, i: u8, lit: bool) -> [u8; 3] {
        let i = if lit || self.dark.is_empty() { i } else { self.dark[i as usize - 1] };
        self.pal[i as usize - 1]
    }
}
