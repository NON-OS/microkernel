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

//! The jobs board: every tab's jobs, as `jobs` lists them in each, with
//! the command line and whether it runs or ended and how. Up and down pick
//! a job; Enter on a running one steps into the console, in its tab
//! (`board_keys`).

use alloc::vec::Vec;

use super::JobLine;

#[derive(Default)]
pub struct Board {
    pub open: bool,
    pub(super) rows: Vec<JobLine>,
    pub(super) row: usize,
    /// `fg <id>`, for the terminal to type at the prompt, and the tab (from
    /// 0) to bring in front first.
    pub typed: Option<Vec<u8>>,
    pub tab: Option<usize>,
}

impl Board {
    pub fn open(&mut self) {
        (self.open, self.row) = (true, 0);
    }

    /// The jobs as they stand now, the pick kept on its job or the nearest
    /// row. True when they changed, so the page must be drawn again.
    pub fn set(&mut self, rows: Vec<JobLine>) -> bool {
        if rows == self.rows {
            return false;
        }
        let was = self.rows.get(self.row).map(|j| (j.tab, j.id));
        self.rows = rows;
        let kept = was.and_then(|w| self.rows.iter().position(|j| (j.tab, j.id) == w));
        self.row = kept.unwrap_or(self.row).min(self.rows.len().saturating_sub(1));
        true
    }
}
