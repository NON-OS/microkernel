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

//! Moving the choice through a list.

use super::{Proofs, View, LIST_HEAD};

impl Proofs {
    /// How many lines the open list has, and which is chosen; `None` on a
    /// page, where the same keys scroll.
    pub fn list(&self) -> Option<(usize, usize)> {
        match self.view {
            View::Board => Some((self.items().len(), self.line)),
            View::Programs => Some((self.rows().len() + LIST_HEAD, self.program)),
            _ => None,
        }
    }

    /// Chooses line `at`, held to the list. True when the choice moved.
    pub fn choose(&mut self, at: usize) -> bool {
        let Some((len, now)) = self.list() else { return false };
        let at = at.min(len.saturating_sub(1));
        match self.view {
            View::Programs => self.program = at,
            _ => self.line = at,
        }
        at != now
    }

    pub fn step(&mut self, by: i32) -> bool {
        let Some((_, now)) = self.list() else { return false };
        self.choose(now.saturating_add_signed(by as isize))
    }
}
