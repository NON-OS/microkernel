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
//! A city that keeps up with a log being written: each call folds in the
//! records appended since the last, read from where the last call stopped.

use nonos_eventlog::{records_after, LogError, HEADER_LEN};

use crate::world::City;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Follow {
    pub city: City,
    /// The byte offset of the next record to fold.
    offset: usize,
}

impl Default for Follow {
    fn default() -> Follow {
        Follow { city: City::new(), offset: HEADER_LEN }
    }
}

impl Follow {
    pub fn new() -> Follow {
        Follow::default()
    }

    /// Folds the records `log` gained since the last call; how many. `log`
    /// must be the same log, grown, that every earlier call was given.
    pub fn catch_up(&mut self, log: &[u8]) -> Result<u32, LogError> {
        let mut after = records_after(log, self.offset);
        let mut folded = 0;
        for record in after.by_ref() {
            self.city.apply(&record?);
            folded += 1;
        }
        self.offset = after.offset();
        Ok(folded)
    }
}
