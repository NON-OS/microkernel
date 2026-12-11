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

//! The input as the rounds read it, and what every round begins and ends
//! with: room made on the ring, and the state of the ring checked against the
//! events the controller wrote.

use xhci_proofs::controller::issue_noop_and_wait;
use xhci_proofs::event_ring::events::{command, CC_SUCCESS};
use xhci_proofs::event_ring::fixture::TRB;
use xhci_proofs::event_ring::producer::{ERDP_EHB_BIT, ERDP_FLAGS};

use super::model::World;

/// The input, a byte at a time; zeros once it runs out.
pub struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self(data)
    }
    pub fn byte(&mut self) -> u8 {
        let Some((&b, rest)) = self.0.split_first() else { return 0 };
        self.0 = rest;
        b
    }
    pub fn spent(&self) -> bool {
        self.0.is_empty()
    }
}

/// Room kept free so a round noise and its own event always fit.
const ROUND_ROOM: usize = 6;

impl World {
    /// Hand back everything pending through a no-op on a ring nothing names.
    pub fn make_room(&mut self) {
        if self.fx.hc.room() >= ROUND_ROOM {
            return;
        }
        let issued = Self::next_command(&self.flush, self.flush_issued);
        self.post(command(issued, CC_SUCCESS, 1));
        let (db, intr) = (self.fx.db(), self.fx.intr());
        let done = issue_noop_and_wait(db, intr, &mut self.flush, &mut self.fx.ring);
        self.flush_issued += 1;
        assert!(done.is_ok(), "the no-op behind the events was not found");
        assert_eq!(self.fx.hc.pending(), 0, "events left behind the no-op's answer");
    }

    /// The state of the ring after a round, against the events written.
    pub fn check(&self) {
        let taken = self.taken();
        assert!(taken <= self.posted.len(), "an event was read before it was written");
        let at = self.fx.hc.segment_bus().start + (taken % self.fx.hc.segment_trbs()) as u64 * TRB;
        assert_eq!(self.fx.dequeue_bus(), at, "the dequeue pointer did not wrap with the ring");
        let erdp = self.fx.hc.erdp();
        assert_eq!(erdp & 0x7, 0, "DESI names the only segment");
        assert_eq!(erdp & !ERDP_FLAGS, at, "ERDP names the next unread TRB");
        assert!(taken == 0 || erdp & ERDP_EHB_BIT != 0, "EHB is cleared with every hand-back");
    }
}
