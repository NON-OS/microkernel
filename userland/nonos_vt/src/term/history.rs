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

//! Scrollback: lines that left the top of the normal screen.

use super::state::Term;
use crate::line::Line;

impl Term {
    pub(super) fn push_history(&mut self, mut line: Line) {
        self.scrolled = self.scrolled.saturating_add(1);
        if self.scrollback_limit == 0 {
            return;
        }
        line.trim();
        self.keep(line);
        self.bound();
        if self.view > 0 {
            /*
             * Someone reading history keeps reading the same lines while
             * output arrives below them.
             */
            self.view = (self.view + 1).min(self.scrollback.len());
        }
    }

    /// Put `line` at the foot of the scrollback, counting what it holds.
    pub(super) fn keep(&mut self, line: Line) {
        self.scrollback_bytes += line.held_bytes();
        self.scrollback.push_back(line);
    }

    /// Drop the oldest lines while the scrollback holds more lines, or more
    /// bytes, than it may: the newest line always stays.
    pub(super) fn bound(&mut self) {
        while self.scrollback.len() > self.scrollback_limit
            || (self.scrollback_bytes > self.scrollback_bytes_limit && self.scrollback.len() > 1)
        {
            let Some(gone) = self.scrollback.pop_front() else { break };
            self.scrollback_bytes = self.scrollback_bytes.saturating_sub(gone.held_bytes());
            self.dropped = self.dropped.saturating_add(1);
        }
    }

    /// The most the scrollback's lines may hold, in bytes, before the oldest
    /// go; what is past it now goes at once.
    pub fn set_history_bytes(&mut self, limit: usize) {
        self.scrollback_bytes_limit = limit;
        self.bound();
        self.view = self.view.min(self.scrollback.len());
    }

    /// What the scrollback's lines hold, in bytes.
    pub fn history_bytes(&self) -> usize {
        self.scrollback_bytes
    }

    /// How many lines its bounds have dropped from the top of the scrollback.
    pub fn history_dropped(&self) -> u64 {
        self.dropped
    }

    /// CSI 3 J: forget the scrollback.
    pub(super) fn clear_history(&mut self) {
        self.scrollback.clear();
        self.scrollback_bytes = 0;
        self.view = 0;
        self.prompts.clear();
        self.touch_all();
    }
}
