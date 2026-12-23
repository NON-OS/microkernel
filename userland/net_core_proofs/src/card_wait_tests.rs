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
    assert_eq!(lease_state(false, w.no_card(500 + NO_CARD_SAY_MS - 1), false), STATE_UNBOUND);
    assert!(w.no_card(500 + NO_CARD_SAY_MS));
    assert_eq!(lease_state(false, w.no_card(500 + NO_CARD_SAY_MS), false), STATE_NO_CARD);
    w.observe(500 + 2 * NO_CARD_SAY_MS, true);
    assert!(!w.no_card(500 + 3 * NO_CARD_SAY_MS), "a driver runs");
    assert_eq!(lease_state(true, true, true), STATE_BOUND);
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
    assert!(DHCP_STATUS.contains("lease_state(false, no_card, crate::iface::no_lease::overdue())"));
}

/*
 * A link that came up and got no answer from DHCP read the same as one still
 * asking, and the Network page said "No address" for both, and for a machine
 * whose link was not up yet. A link that has waited the lease wait now says
 * no lease, and goes back once one is held.
 */
#[test]
fn a_link_with_no_lease_after_the_wait_says_so_and_a_lease_ends_it() {
    use crate::card_wait::{lease_state, STATE_BOUND, STATE_NO_LEASE, STATE_UNBOUND};
    use crate::lease_wait::{LeaseWait, NO_LEASE_SAY_MS};
    let mut w = LeaseWait::new();
    w.observe(1_000, 7, false);
    assert!(!w.overdue(1_000 + NO_LEASE_SAY_MS - 1, 7));
    assert_eq!(lease_state(false, false, w.overdue(1_000 + NO_LEASE_SAY_MS - 1, 7)), STATE_UNBOUND);
    assert!(w.overdue(1_000 + NO_LEASE_SAY_MS, 7));
    assert_eq!(lease_state(false, false, w.overdue(1_000 + NO_LEASE_SAY_MS, 7)), STATE_NO_LEASE);
    assert!(!w.overdue(1_000 + NO_LEASE_SAY_MS, 0), "no link bound is waiting, not no lease");
    w.observe(30_000, 7, true);
    assert!(!w.overdue(30_000, 7), "a lease is held");
    assert_eq!(lease_state(true, false, true), STATE_BOUND);
}

const _: () = assert!(crate::card_wait::STATE_NO_LEASE < crate::card_wait::STATE_BOUND);
