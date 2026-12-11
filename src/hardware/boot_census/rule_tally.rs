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

//! How many of the rows of a census came up, were absent, were missing or were
//! held, and whether that is green: no row missing.

use super::{Row, Seen};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub up: u8,
    pub absent: u8,
    pub missing: u8,
    pub held: u8,
}

impl Tally {
    pub fn of(rows: &[Row]) -> Tally {
        let mut t = Tally::default();
        let mut i = 0;
        while i < rows.len() {
            match rows[i].seen {
                Seen::Up => t.up += 1,
                Seen::Absent(_) => t.absent += 1,
                Seen::Missing(_) => t.missing += 1,
                Seen::Held(_) => t.held += 1,
            }
            i += 1;
        }
        t
    }

    pub fn green(&self) -> bool {
        self.missing == 0
    }
}
