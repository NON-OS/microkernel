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
//! When net.core says no network card started: once, a minute after
//! it first looked and found no NIC driver running, and never while one runs.

use crate::card_wait::{CardWait, NO_CARD_SAY_MS};

#[test]
fn no_driver_is_said_once_after_the_wait() {
    let mut w = CardWait::new();
    assert!(!w.observe(500, false));
    assert!(!w.observe(500 + NO_CARD_SAY_MS - 1, false));
    assert!(w.observe(500 + NO_CARD_SAY_MS, false));
    assert!(!w.observe(500 + 10 * NO_CARD_SAY_MS, false), "once");
}

#[test]
fn a_running_driver_is_never_said() {
    let mut w = CardWait::new();
    for t in 0..100 {
        assert!(!w.observe(t * 1_000, true));
    }
}

#[test]
fn a_driver_that_came_up_then_went_starts_the_wait_again() {
    let mut w = CardWait::new();
    assert!(!w.observe(0, false));
    assert!(!w.observe(5_000, true));
    assert!(!w.observe(6_000, false));
    assert!(!w.observe(6_000 + NO_CARD_SAY_MS - 1, false));
    assert!(w.observe(6_000 + NO_CARD_SAY_MS, false));
}

/*
 * With no card NØNOS can start, the lease status said "not bound", the same
 * as a cable waiting for DHCP, and every screen told a person to wait for an
 * address that could never come. It now says no card, as a state every
 * reader of "bound" takes as not bound, and goes back once a driver runs.
 */
#[test]
fn the_lease_status_says_no_card_after_the_wait_and_not_once_a_driver_runs() {
    use crate::card_wait::{lease_state, STATE_BOUND, STATE_NO_CARD, STATE_UNBOUND};
    let mut w = CardWait::new();
    w.observe(500, false);
    assert!(!w.no_card(500 + NO_CARD_SAY_MS - 1));
    assert_eq!(lease_state(false, w.no_card(500 + NO_CARD_SAY_MS - 1)), STATE_UNBOUND);
    assert!(w.no_card(500 + NO_CARD_SAY_MS));
    assert_eq!(lease_state(false, w.no_card(500 + NO_CARD_SAY_MS)), STATE_NO_CARD);
    w.observe(500 + 2 * NO_CARD_SAY_MS, true);
    assert!(!w.no_card(500 + 3 * NO_CARD_SAY_MS), "a driver runs");
    assert_eq!(lease_state(true, true), STATE_BOUND);
}

// No card is read as not bound by every reader that takes `>= 3` as bound.
const _: () = assert!(crate::card_wait::STATE_NO_CARD < crate::card_wait::STATE_BOUND);

const DHCP_STATUS: &str = include_str!("../../capsule_net_core/src/server/handlers/dhcp_status.rs");
const STORE: &str = include_str!("../../capsule_net_core/src/state/store.rs");

/*
 * Nothing leaves and DHCP never asks with no card: its socket is made only
 * where a started card's interface and device are stored, and the status
 * reads the state from the wait above.
 */
#[test]
fn dhcp_is_made_only_with_a_started_card_and_the_status_reads_the_wait() {
    assert!(STORE.contains("pub fn store((iface, device): (Interface, NicDevice))"));
    assert_eq!(STORE.matches("dhcp::create(").count(), 1);
    assert!(DHCP_STATUS.contains("lease_state(false, crate::setup::no_card("));
}
