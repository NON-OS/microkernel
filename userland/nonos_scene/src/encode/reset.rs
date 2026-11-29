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
use super::{Depth, Encoder, INK};

impl Encoder {
    /// Clear to the ink ground and forget what is on screen.
    pub fn reset(&mut self, out: &mut Vec<u8>) {
        out.extend_from_slice(b"\x1b[0m");
        self.ground(out);
        out.extend_from_slice(b"\x1b[2J\x1b[H\x1b[?25l");
        self.prev.clear();
        self.pen = None;
    }

    fn ground(&self, out: &mut Vec<u8>) {
        match self.depth {
            Depth::True => sgr_rgb(out, 48, INK),
            Depth::Ansi256 => {
                out.extend_from_slice(b"\x1b[48;5;");
                num(out, 232);
                out.push(b'm');
            }
            Depth::Mono => {}
        }
    }
}
