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

//! The inbox: the one session that takes mail other clients sealed to the
//! address of this client, which came back on no reply block and so names no
//! session of its own.
//!
//! At most one session holds it, by serial. A second asking is refused rather
//! than sharing it, since mail with no owner has no right place among two.
//! The holder closing frees it, and with no holder such mail is dropped.

use spin::Mutex;

/// Who holds the inbox, if anyone.
pub struct Inbox {
    holder: Option<u64>,
}

impl Default for Inbox {
    fn default() -> Self {
        Self::new()
    }
}

impl Inbox {
    pub const fn new() -> Self {
        Self { holder: None }
    }

    /// Take the inbox for the session with `serial`. True when that session
    /// now holds it, whether just now or already; false when another does.
    pub fn claim(&mut self, serial: u64) -> bool {
        match self.holder {
            None => {
                self.holder = Some(serial);
                true
            }
            Some(holder) => holder == serial,
        }
    }

    /// Free the inbox if the session with `serial` holds it, and say whether
    /// it did.
    pub fn release(&mut self, serial: u64) -> bool {
        if self.holder != Some(serial) {
            return false;
        }
        self.holder = None;
        true
    }

    /// The serial of the session holding the inbox, if any.
    pub fn holder(&self) -> Option<u64> {
        self.holder
    }
}

/// The inbox of this client.
pub static INBOX: Mutex<Inbox> = Mutex::new(Inbox::new());

/// Free the inbox if the session with `serial`, which closed, held it.
pub fn release(serial: u64) {
    INBOX.lock().release(serial);
}
