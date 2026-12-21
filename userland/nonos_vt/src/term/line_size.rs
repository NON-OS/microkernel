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
//! The ink of the duration beside a command block.
//! Doubled lines: the size a line is drawn at, and the half of the columns
//! a doubled one holds, which the cursor and wrapping stop at.

use super::state::Term;
use crate::line::LineSize;

impl Term {
    /// The characters row `y` of the screen holds: half the columns on a
    /// doubled line.
    pub(super) fn line_cols(&self, y: usize) -> usize {
        self.scr_ref().lines.get(y).map_or(self.cols, |l| l.size.columns(self.cols))
    }

    /// DECDWL, DECDHL and DECSWL: the cursor's line drawn at `size`. A cursor
    /// past the half a doubled line holds moves back to its last column.
    pub(super) fn line_size(&mut self, size: LineSize) {
        let y = self.scr_ref().cur.y;
        self.scr().lines[y].size = size;
        let last = self.line_cols(y) - 1;
        let cur = &mut self.scr().cur;
        if cur.x > last {
            cur.x = last;
            cur.pending_wrap = false;
        }
        self.touch(y);
    }
}
