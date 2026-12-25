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

//! What of a line is text, and dropping the rest when it leaves the screen,
//! or copying it without.

use super::Line;
use crate::cell::Cell;

impl Line {
    /// Cells up to the last one a reader would miss.
    pub fn content_len(&self) -> usize {
        self.cells.iter().rposition(|c| !c.is_plain_blank()).map_or(0, |i| i + 1)
    }

    /// Drop trailing blanks, for a line leaving the screen. A wrapped line
    /// keeps them: its spaces run on into the next line and are text.
    pub fn trim(&mut self) {
        if !self.wrapped {
            let n = self.content_len();
            self.cells.truncate(n);
            /*
             * A line kept in the scrollback is never written again as it
             * stands, so the room past its text is given back: truncate
             * keeps the whole width it was made with.
             */
            self.cells.shrink_to_fit();
        }
    }

    /// The bytes the line holds on the heap and in the slot it is kept in:
    /// what a bound on the scrollback's memory counts.
    pub fn held_bytes(&self) -> usize {
        let marks: usize = self.marks.iter().map(|m| m.capacity()).sum();
        core::mem::size_of::<Line>()
            + self.cells.capacity() * core::mem::size_of::<Cell>()
            + self.marks.capacity() * core::mem::size_of::<alloc::string::String>()
            + marks
    }

    /// The line as it goes to the scrollback, copied with no more room
    /// than it keeps: its text, or the whole width when it wrapped. The
    /// same as a copy then `trim`, without the copy at the screen's width
    /// and the second one that gives it back.
    pub fn kept(&self) -> Line {
        let n = if self.wrapped { self.cells.len() } else { self.content_len() };
        Line {
            cells: self.cells[..n].to_vec(),
            wrapped: self.wrapped,
            size: self.size,
            marks: self.marks.clone(),
        }
    }
}
