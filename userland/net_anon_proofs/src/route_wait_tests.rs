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

//! The directory of net.anon waiting for the chosen route
//! (capsule_net_anon manager/route_wait_rule.rs), both ways: a sweep that
//! only the route refused waits, and reads the route at most once each
//! READ_EVERY_SECONDS while Nym is chosen; once Tor or Direct is chosen it
//! wakes and asks the directory again. A sweep that met anything else is
//! left to the backoff of a network not yet up.

use crate::route_wait_rule::{
    carries, route_refused, turn, waits, Turn, READ_EVERY_SECONDS, ROUTE_REFUSED,
};

/// What a net.anon call adds to a service errno (tcp_client errno.rs).
const E_ERRNO: u16 = 30;

#[test]
fn only_the_route_refusal_of_net_tcp_is_a_route_refusal() {
    assert!(route_refused(E_ERRNO + ROUTE_REFUSED, E_ERRNO));
    assert_eq!(E_ERRNO + ROUTE_REFUSED, 44, "the errno the directory logged on every sweep");
    for other in [E_ERRNO + 5, E_ERRNO + 12, 25, 26, 8, ROUTE_REFUSED] {
        assert!(!route_refused(other, E_ERRNO), "{other}");
    }
}

#[test]
fn a_sweep_only_the_route_refused_waits_and_no_other() {
    assert!(waits(0, true, false));
    assert!(!waits(1, true, false), "a certificate came");
    assert!(!waits(0, true, true), "a connect was accepted");
    assert!(!waits(0, false, false), "nothing was refused for the route");
}

#[test]
fn only_tor_or_direct_carries_net_anon() {
    assert!(carries(true, false), "Tor");
    assert!(carries(false, true), "Direct");
    assert!(!carries(false, false), "Nym, or a route this build does not know");
}

#[test]
fn while_nym_is_chosen_it_waits_and_reads_the_route_only_now_and_then() {
    let reads = core::cell::Cell::new(0);
    let nym = || {
        reads.set(reads.get() + 1);
        carries(false, false)
    };
    assert_eq!(turn(true, 100, 100, nym), Turn::Hold);
    assert_eq!(turn(true, 100, 100 + READ_EVERY_SECONDS - 1, nym), Turn::Hold);
    assert_eq!(reads.get(), 0, "the route is not read every turn");
    assert_eq!(turn(true, 100, 100 + READ_EVERY_SECONDS, nym), Turn::StillHeld);
    assert_eq!(reads.get(), 1);
}

#[test]
fn once_tor_or_direct_is_chosen_it_wakes() {
    let later = READ_EVERY_SECONDS;
    assert_eq!(turn(true, 0, later, || carries(true, false)), Turn::Wake);
    assert_eq!(turn(true, 0, later, || carries(false, true)), Turn::Wake);
}

#[test]
fn a_directory_not_waiting_goes_on_and_reads_no_route() {
    assert_eq!(turn(false, 0, 1_000, || unreachable!("no route read")), Turn::Go);
    assert_eq!(turn(false, 0, 0, || unreachable!("no route read")), Turn::Go);
}
