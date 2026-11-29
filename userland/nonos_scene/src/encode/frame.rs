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

use super::sgr::num;
use super::Encoder;
use crate::Cell;

impl Encoder {
    /// Write the cells of a `cols`-wide frame whose top row is screen row
    /// `top` (0-based), returning nothing; the bytes go to `out`.
    pub fn frame(&mut self, cells: &[Cell], cols: usize, top: usize, out: &mut Vec<u8>) {
        let full = self.prev.len() != cells.len();
        let mut cursor: Option<usize> = None;
        for (i, c) in cells.iter().enumerate() {
            if !full && self.prev[i] == *c {
                continue;
            }
            if cursor != Some(i) {
                out.extend_from_slice(b"\x1b[");
                num(out, (top + i / cols + 1) as u32);
                out.push(b';');
                num(out, (i % cols + 1) as u32);
                out.push(b'H');
            }
            self.pen_for(c, out);
            // A cell's byte is Latin-1: ASCII as itself, the brand's Ø (0xD8)
            // as its two UTF-8 bytes; a picture cell is an upper half block.
            match c.ch {
                b' ' if self.depth != super::Depth::Mono => {
                    out.extend_from_slice("\u{2580}".as_bytes())
                }
                ch if ch.is_ascii_graphic() || ch == b' ' => out.push(ch),
                0xd8 => out.extend_from_slice("\u{d8}".as_bytes()),
                _ => out.push(b'?'),
            }
            // The cursor wraps at the right edge only on some terminals.
            cursor = if (i + 1) % cols == 0 { None } else { Some(i + 1) };
        }
        self.prev.clear();
        self.prev.extend_from_slice(cells);
    }
}
