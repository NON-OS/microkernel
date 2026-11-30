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

//! The sockets as a whole: which lapse, whether any is left, which capture.

use super::{Client, Clients, LEASE_MS};

impl Clients {
    /// Close every socket whose holder has ended or whose lease ran out;
    /// whether any was.
    pub fn expire(&mut self, now: u64, alive: impl Fn(u32) -> bool) -> bool {
        let mut any = false;
        for (slot, s) in self.slots.iter_mut().enumerate() {
            if s.is_some_and(|c| !alive(c.pid) || now.saturating_sub(c.last_ms) >= LEASE_MS) {
                *s = None;
                self.opened[slot] = 0;
                any = true;
            }
        }
        any
    }

    /// Whether any socket is open.
    pub fn any(&self) -> bool {
        self.slots.iter().any(Option::is_some)
    }

    /// The capturing sockets, for the reader's slowest cursor.
    pub fn capturing(&self) -> impl Iterator<Item = &Client> {
        self.slots.iter().flatten().filter(|c| c.capture)
    }
}
