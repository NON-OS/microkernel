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

//! ERDP handed back by the interrupt poll and the bulk wait as they read, and
//! after the last slot of the segment, at its base.

use super::erdp_tests::assert_handed_back;
use super::events::{numbered, port_change, transfer, CC_SUCCESS};
use super::fixture::{Fixture, BULK_IN_DCI, INT_DCI, SLOT};
use super::producer::ERDP_EHB_BIT;
use crate::controller::{bulk_transfer, drain_events, poll_interrupt_in, IntrPoll};

#[test]
fn the_interrupt_poll_hands_back_what_it_takes() {
    let mut fx = Fixture::new();
    let mut res = fx.hid_slot();
    let issued = res.interrupt[0].ring.enqueue_phys();
    fx.hc.post(transfer(issued, CC_SUCCESS, 0, SLOT, INT_DCI));
    let got = poll_interrupt_in(fx.db(), fx.intr(), &mut fx.ring, &mut res, INT_DCI, 8);
    assert!(matches!(got, Ok(IntrPoll::Complete(8))));
    assert_handed_back(&fx);
    assert_eq!(fx.hc.pending(), 0);
}

#[test]
fn the_bulk_wait_hands_back_as_it_reads() {
    let mut fx = Fixture::new();
    let mut pipes = fx.bulk_pipes();
    let issued = pipes.in_ring.enqueue_phys();
    fx.hc.post(port_change(1));
    fx.hc.post(transfer(issued, CC_SUCCESS, 0, SLOT, BULK_IN_DCI));
    let moved = bulk_transfer(fx.db(), fx.intr(), &mut fx.ring, &mut pipes, SLOT, true, 512);
    assert_eq!(moved, Ok(512));
    assert_handed_back(&fx);
    assert_eq!(fx.hc.pending(), 0);
}

#[test]
fn the_hand_back_after_the_last_slot_names_the_segment_base() {
    let mut fx = Fixture::new();
    for n in 0..fx.hc.segment_trbs() {
        fx.hc.post(numbered(n as u32));
        assert_eq!(drain_events(fx.intr(), &mut fx.ring).count, 1);
        assert_handed_back(&fx);
    }
    assert_eq!(fx.hc.erdp(), fx.hc.segment_bus().start | ERDP_EHB_BIT);
}
