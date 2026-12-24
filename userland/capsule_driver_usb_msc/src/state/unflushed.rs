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

//! Whether the device holds writes it took that no flush has put down
//! since. A stick keeps them in its own cache, and a stick pulled out loses
//! them; one plugged back in is let go and found again (scan/release.rs).
//! The kernel's next flush on it would pass, and a file written before the
//! pull and closed after it would read as saved. One let go with writes
//! not flushed is served no more this boot instead.

use super::types::State;
use crate::protocol::{OP_BLK_FLUSH, OP_BLK_WRITE};

impl State {
    /// The kernel's request of `op` was answered, done or not. A WRITE done
    /// sits in the device's cache; a flush done put it down. A flush that
    /// fails leaves the writes where they were.
    pub fn answered(&mut self, op: u16, done: bool) {
        match (op, done) {
            (OP_BLK_WRITE, true) => self.unflushed = true,
            (OP_BLK_FLUSH, true) => self.unflushed = false,
            _ => {}
        }
    }

    /// Whether a WRITE was done since the last flush done.
    pub fn unflushed(&self) -> bool {
        self.unflushed
    }
}
