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

//! The ledger itself: a fragment recorded as it goes out and let go of as
//! its acknowledgement comes home, within the bounds of what it may hold.

use alloc::vec::Vec;

use super::limits::{
    Outstanding, LEDGER_FRAG_ID, LEDGER_RECIPIENT, MAX_HELD, MAX_HELD_BYTES, MAX_WAIT_MS,
};

pub struct Ledger {
    pub(super) held: Vec<Outstanding>,
    pub(super) bytes: usize,
}

impl Default for Ledger {
    fn default() -> Self {
        Self::new()
    }
}

impl Ledger {
    pub const fn new() -> Self {
        Self { held: Vec::new(), bytes: 0 }
    }

    /// Fragments held.
    pub fn len(&self) -> usize {
        self.held.len()
    }

    pub fn is_empty(&self) -> bool {
        self.held.is_empty()
    }

    /// Plaintext bytes held.
    pub fn bytes(&self) -> usize {
        self.bytes
    }

    /// When the next fragment falls due, if any is held. Lets the idle loop
    /// pass over the ledger with one comparison when nothing is late.
    pub fn next_due(&self) -> Option<i64> {
        self.held.iter().map(|o| o.due_ms).min()
    }

    /// Record a fragment that has just gone out for the `sends`th time.
    ///
    /// Returns how many older fragments were let go to make room.
    pub fn sent(
        &mut self,
        frag_id: [u8; LEDGER_FRAG_ID],
        recipient: [u8; LEDGER_RECIPIENT],
        fragment: Vec<u8>,
        now_ms: i64,
        wait_ms: i64,
        sends: u8,
    ) -> usize {
        // The same fragment again replaces its record rather than doubling it.
        self.acked(&frag_id);
        let wait_ms = wait_ms.clamp(0, MAX_WAIT_MS);
        self.bytes += fragment.len();
        self.held.push(Outstanding {
            frag_id,
            recipient,
            fragment,
            due_ms: now_ms.saturating_add(wait_ms),
            wait_ms,
            sends,
        });
        let mut evicted = 0;
        while self.held.len() > MAX_HELD || (self.bytes > MAX_HELD_BYTES && self.held.len() > 1) {
            let oldest = self.held.remove(0);
            self.bytes -= oldest.fragment.len();
            evicted += 1;
        }
        evicted
    }

    /// The acknowledgement for `frag_id` came home. Returns whether it was
    /// one this ledger was waiting on: an acknowledgement for a fragment
    /// already resent and answered twice is normal and changes nothing.
    pub fn acked(&mut self, frag_id: &[u8; LEDGER_FRAG_ID]) -> bool {
        let Some(at) = self.held.iter().position(|o| &o.frag_id == frag_id) else {
            return false;
        };
        let done = self.held.remove(at);
        self.bytes -= done.fragment.len();
        true
    }
}
