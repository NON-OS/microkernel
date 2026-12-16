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
//! The publishes waiting on the person: at most four at once, each kept
//! with the proposal it asked for, so that only that proposal is ever
//! sealed for its ticket, and dropped on its final answer or when its
//! asker takes it back; one ask waits per asker at a time. A full table
//! drops by age alone, past the minute a code stands on the strip, and
//! never asks the kernel: only the poll of the asker may collect an answer.

use alloc::vec::Vec;

pub const SLOTS: usize = 4;
/// Past the minute an ask stands on the strip, with room to spare.
pub const STALE_MS: u64 = 75_000;

pub struct Entry {
    pub ticket: u64,
    pub pid: u32,
    pub proposal: Vec<u8>,
    pub digest: [u8; 32],
    pub nonce: [u8; 16],
    /// The app the proposal names, whose key seals it.
    pub app: Vec<u8>,
    /// The keyring clock when it was asked.
    pub at_ms: u64,
}

pub struct Pending {
    slots: [Option<Entry>; SLOTS],
}

impl Default for Pending {
    fn default() -> Self {
        Self::new()
    }
}

impl Pending {
    pub const fn new() -> Self {
        Self { slots: [None, None, None, None] }
    }

    pub fn has_room(&self) -> bool {
        self.slots.iter().any(Option::is_none)
    }

    /// False when every slot is taken.
    pub fn put(&mut self, e: Entry) -> bool {
        match self.slots.iter_mut().find(|s| s.is_none()) {
            Some(slot) => {
                *slot = Some(e);
                true
            }
            None => false,
        }
    }

    /// Whether `pid` has an ask waiting already: one at a time each.
    pub fn holds(&self, pid: u32) -> bool {
        self.slots.iter().flatten().any(|e| e.pid == pid)
    }

    pub fn find(&self, ticket: u64) -> Option<&Entry> {
        self.slots.iter().flatten().find(|e| e.ticket == ticket)
    }

    pub fn take(&mut self, ticket: u64) -> Option<Entry> {
        let slot =
            self.slots.iter_mut().find(|s| s.as_ref().is_some_and(|e| e.ticket == ticket))?;
        slot.take()
    }

    /// Drops every entry asked more than STALE_MS before `now_ms`.
    pub fn sweep(&mut self, now_ms: u64) {
        for slot in self.slots.iter_mut() {
            if slot.as_ref().is_some_and(|e| now_ms.saturating_sub(e.at_ms) > STALE_MS) {
                *slot = None;
            }
        }
    }
}
