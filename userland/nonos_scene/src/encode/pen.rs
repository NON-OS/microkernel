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

use alloc::vec::Vec;

use super::sgr::{num, sgr_rgb};
use super::{xterm256, Depth, Encoder};
use crate::Cell;

impl Encoder {
    /// Set the colours for `c`: a picture cell is drawn as an upper half
    /// block, its upper pixel the foreground and its lower the background;
    /// a glyph over the picture keeps the upper pixel behind it.
    pub(super) fn pen_for(&mut self, c: &Cell, out: &mut Vec<u8>) {
        let fg = if c.ch == b' ' { c.px[0] } else { c.rgb };
        let bg = if c.ch == b' ' { c.px[1] } else { c.px[0] };
        let want = (fg, bg, c.bold);
        if self.pen == Some(want) {
            return;
        }
        match self.depth {
            Depth::True => {
                sgr_rgb(out, 38, fg);
                sgr_rgb(out, 48, bg);
            }
            Depth::Ansi256 => {
                for (lead, rgb) in [(&b"\x1b[38;5;"[..], fg), (&b"\x1b[48;5;"[..], bg)] {
                    out.extend_from_slice(lead);
                    num(out, xterm256(rgb) as u32);
                    out.push(b'm');
                }
            }
            Depth::Mono => {}
        }
        if self.pen.map(|p| p.2) != Some(c.bold) {
            out.extend_from_slice(if c.bold { b"\x1b[1m" } else { b"\x1b[22m" });
        }
        self.pen = Some(want);
    }
}
