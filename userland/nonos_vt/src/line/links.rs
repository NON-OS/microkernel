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

//! The hyperlink targets a line's cells name.

use alloc::vec::Vec;

use super::Line;

impl Line {
    /// Each link its cells name, once, in order; empty for a line with none.
    pub fn link_ids(&self) -> Vec<u16> {
        let mut ids: Vec<u16> = Vec::new();
        for c in self.cells.iter().filter(|c| c.link != 0) {
            if ids.last() != Some(&c.link) && !ids.contains(&c.link) {
                ids.push(c.link);
            }
        }
        ids
    }
}
