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

use super::super::super::limits::TRUNC_DEPTH;
use super::meta::RESETS;
use super::state::Builder;

impl Builder {
    /// Close the current node to keep the stack within its cap, undoing what
    /// opening it did to the list of active formatting elements so that it
    /// is not reopened by the next character.
    ///
    /// Closing a table part, a template or another element the insertion
    /// mode is derived from would leave the mode naming an element no longer
    /// open: "in cell" with no cell, whose end then hunts the whole stack.
    /// So the mode is reset from what stays open (13.2.4.1), the step the
    /// spec takes after it closes a table or a template.
    pub(super) fn make_room(&mut self) {
        if self.open.len() <= 1 {
            return;
        }
        let Some(id) = self.pop() else {
            return;
        };
        self.dom.truncated |= TRUNC_DEPTH;
        self.remove_fmt(id);
        let markers = ["applet", "caption", "marquee", "object", "td", "template", "th"];
        if self.is_any(id, &markers) {
            self.clear_to_marker();
        }
        if self.is(id, "template") {
            self.tmpl.pop();
        }
        if self.meta_of(id) & RESETS != 0 {
            self.reset_mode();
        }
    }
}
