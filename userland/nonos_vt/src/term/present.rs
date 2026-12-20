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

//! The emoji form a variation selector asks for, under ?2027: the character
//! before U+FE0F is redrawn two cells wide, as its emoji glyph is drawn.
//!
//! Off by default: xterm and wcwidth keep that character one cell, and a
//! program that did not ask counts its columns that way. The character keeps
//! the colours and marks it was written with, and moves whole to the next
//! line when the edge leaves no room, as any wide character does.

use alloc::string::String;

use super::state::Term;
use crate::cell::attr;

pub(super) const EMOJI_SELECTOR: char = '\u{FE0F}';

impl Term {
    /// Widen the narrow character the cursor last passed over. With no
    /// room before the edge and wrapping off, it stays narrow.
    pub(super) fn widen_prev(&mut self) {
        let Some(x) = self.prev_x() else { return };
        let y = self.scr_ref().cur.y;
        let line = &self.scr_ref().lines[y];
        let cell = line.cell(x);
        if cell.is_wide() || cell.ch == ' ' {
            return;
        }
        if x + 1 >= self.cols && !self.modes.autowrap {
            return;
        }
        let marks = line.marks_of(&cell).map(String::from);
        let insert = self.modes.insert;
        let scr = self.scr();
        let blank = scr.blank();
        if insert {
            scr.lines[y].delete_cells(x, 1, blank);
        } else {
            scr.lines[y].put(x, blank);
        }
        let pen = scr.cur.pen;
        scr.cur.pen.fg = cell.fg;
        scr.cur.pen.bg = cell.bg;
        scr.cur.pen.attr = cell.attr & attr::PEN;
        scr.cur.pen.link = cell.link;
        scr.cur.x = x;
        scr.cur.pending_wrap = false;
        self.touch(y);
        self.put_glyph(cell.ch, 2);
        self.scr().cur.pen = pen;
        for m in marks.iter().flat_map(|s| s.chars()) {
            self.attach_mark(m);
        }
    }
}
