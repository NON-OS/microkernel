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

//! Cells to terminal bytes. Only cells that changed since the last frame are
//! written, so a still scene costs nothing to keep on screen and a few
//! moving lights cost a few cells. Every sequence here is plain ECMA-48:
//! CUP to move, SGR for colour and bold. Nothing is read back from the
//! terminal, so there is no input to parse.

mod frame;
mod pen;
mod reset;
mod sgr;
mod xterm256;

pub use xterm256::xterm256;

use alloc::vec::Vec;

use crate::Cell;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Depth {
    /// 24-bit colour, `ESC[38;2;r;g;bm`.
    True,
    /// The xterm 256-colour palette: its 6x6x6 cube and grey ramp.
    Ansi256,
    /// No colour: the glyph alone carries the image.
    Mono,
}

/// The NØNOS ink ground, #0A0B0D.
pub const INK: [u8; 3] = [0x0a, 0x0b, 0x0d];

pub struct Encoder {
    pub depth: Depth,
    prev: Vec<Cell>,
    pen: Option<([u8; 3], [u8; 3], bool)>,
}

impl Encoder {
    pub fn new(depth: Depth) -> Encoder {
        Encoder { depth, prev: Vec::new(), pen: None }
    }

    /// The pen is unknown after the caller writes its own sequences.
    pub fn forget_pen(&mut self) {
        self.pen = None;
    }
}
