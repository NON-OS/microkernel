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

//! Moving the highlight of an open list, reading its selection again, and
//! keeping the highlighted row in view.

use super::{SelectList, MAX_ROWS};
use crate::browser::dom::Dom;

impl SelectList {
    /// Move the highlight `delta` choosable rows down (negative: up),
    /// stopping at either end.
    pub fn step(&mut self, delta: i32) {
        let down = delta > 0;
        for _ in 0..delta.unsigned_abs() {
            let next = match down {
                true => (self.hi + 1..self.rows.len()).find(|&i| self.rows[i].choosable()),
                false => (0..self.hi).rev().find(|&i| self.rows[i].choosable()),
            };
            match next {
                Some(i) => self.hi = i,
                None => break,
            }
        }
        self.keep_in_view();
    }

    /// Highlight the first choosable row, or the last.
    pub fn to_end(&mut self, last: bool) {
        let mut ids = (0..self.rows.len()).filter(|&i| self.rows[i].choosable());
        let at = match last {
            true => ids.next_back(),
            false => ids.next(),
        };
        if let Some(i) = at {
            self.hi = i;
        }
        self.keep_in_view();
    }

    /// The option the highlighted row stands for, if it can be chosen.
    pub fn highlighted(&self) -> Option<usize> {
        self.rows.get(self.hi).filter(|r| r.choosable()).map(|r| r.id)
    }

    /// Read again which options are selected, after a choice.
    pub fn refresh(&mut self, dom: &Dom) {
        for r in self.rows.iter_mut().filter(|r| !r.heading) {
            r.selected = dom.nodes.get(r.id).is_some_and(|n| n.attr("selected").is_some());
        }
    }

    /// How many rows are shown at once.
    pub fn shown(&self) -> usize {
        self.rows.len().min(self.fits.clamp(1, MAX_ROWS))
    }

    pub(super) fn keep_in_view(&mut self) {
        let n = self.shown();
        if self.hi < self.first {
            self.first = self.hi;
        } else if self.hi >= self.first + n {
            self.first = self.hi + 1 - n;
        }
    }
}
