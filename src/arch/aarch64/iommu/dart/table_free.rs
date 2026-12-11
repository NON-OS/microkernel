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

//! Taking a space tables back (table.rs): every table a walk from the
//! root can reach, the root last, each handed to `Tables::free`. Only once
//! no stream is attached to the space, so no walk can reach them.

use super::pte;
use super::table::{Space, Tables};

impl Space {
    /// Free every table of the space. The pages its leaves name are the
    /// those of mapper, not the tables', and are left alone.
    pub fn free_tables<T: Tables>(self, t: &mut T) {
        free_level(&self, t, self.root, 0);
    }
}

fn free_level<T: Tables>(space: &Space, t: &mut T, table: u64, level: u32) {
    if level + 1 < space.geometry.levels {
        for i in 0..super::geometry::ENTRIES {
            let e = t.read(table, i);
            if pte::valid(e) {
                free_level(space, t, pte::target(e), level + 1);
            }
        }
    }
    t.free(table);
}
