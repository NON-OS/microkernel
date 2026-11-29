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

use super::state::Builder;

/*
 * Every walk here stops above the root html element: callers check scope
 * first, but should the element sought be gone after all, emptying the stack
 * would leave later tokens nothing to insert into.
 */
impl Builder {
    /// Pop until an HTML element named `name` has been popped, or only the
    /// root is left.
    pub(in super::super) fn pop_until(&mut self, name: &str) {
        while self.open.len() > 1 {
            let Some(id) = self.pop() else {
                return;
            };
            if self.is(id, name) {
                return;
            }
        }
    }

    /// Pop until an HTML element with one of `names` has been popped, or
    /// only the root is left.
    pub(in super::super) fn pop_until_any(&mut self, names: &[&str]) {
        while self.open.len() > 1 {
            let Some(id) = self.pop() else {
                return;
            };
            if self.is_any(id, names) {
                return;
            }
        }
    }

    /// Pop until only `len` elements are open, never the root.
    pub(in super::super) fn open_truncate(&mut self, len: usize) {
        while self.open.len() > len.max(1) {
            self.pop();
        }
    }
}
