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

//! The route the user chose, held in net.core and not left to the client
//! library (ledger H-17): off the Direct route a TCP connect or a UDP send
//! to an address the caller names is the anonymity transports' alone, so an
//! app holding Network cannot reach the clearnet around Nym or Tor.

use super::listeners::gate::{connect_allowed, connect_allowed_to};
use nonos_policy_proto::route;
use smoltcp::wire::{IpAddress, Ipv4Address};

/// The choice a stored byte maps to, as the gates take it.
fn c(stored: Option<u8>) -> crate::route_choice::Choice {
    crate::route_choice::choice(stored).choice
}

const NYM: u32 = 41;
const ANON: u32 = 42;
const APP: u32 = 77;
const SOCKETS: u32 = 31;

fn transports() -> [Option<u32>; 2] {
    [Some(NYM), Some(ANON)]
}

#[test]
fn on_direct_anyone_may_connect() {
    for sender in [APP, SOCKETS, NYM, ANON, 1] {
        // Only a build with Direct allows anyone; a release build reads the
        // Direct byte as the Nym mixnet, where only the transports may.
        let allowed = cfg!(feature = "direct-route") || sender == NYM || sender == ANON;
        assert_eq!(
            connect_allowed(sender, &transports(), c(Some(route::DIRECT))),
            allowed,
            "pid {sender}"
        );
    }
}

#[test]
fn off_direct_an_app_and_net_sockets_are_refused() {
    for chosen in
        [None, Some(route::DIRECT.wrapping_add(1)), Some(route::DIRECT.wrapping_add(2)), Some(0xFF)]
    {
        for sender in [APP, SOCKETS, 0, u32::MAX] {
            assert!(
                !connect_allowed(sender, &transports(), c(chosen)),
                "pid {sender} on {chosen:?}"
            );
        }
    }
}

#[test]
fn off_direct_the_transports_still_reach_their_entry_nodes() {
    let chosen = Some(route::DIRECT.wrapping_add(1));
    assert!(connect_allowed(NYM, &transports(), c(chosen)));
    assert!(connect_allowed(ANON, &transports(), c(chosen)));
}

#[test]
fn an_unregistered_transport_lets_no_one_through() {
    let chosen = Some(route::DIRECT.wrapping_add(1));
    assert!(!connect_allowed(0, &[Some(0), None], c(chosen)), "pid 0 is no registration");
    assert!(!connect_allowed(APP, &[None, None], c(chosen)));
}

/// The host dev-mirror relay as the user network of QEMU gives it.
const MIRROR: IpAddress = IpAddress::Ipv4(Ipv4Address::new(10, 0, 2, 2));

#[test]
fn a_named_destination_is_held_to_the_route_as_any_other() {
    let off = Some(route::DIRECT.wrapping_add(1));
    let clearnet = IpAddress::Ipv4(Ipv4Address::new(93, 184, 216, 34));
    assert!(!connect_allowed_to(APP, &transports(), c(off), clearnet, 443));
    assert!(connect_allowed_to(NYM, &transports(), c(off), clearnet, 443));
    // Only a build with Direct allows it; a release build reads the
    // Direct byte as the Nym mixnet.
    assert_eq!(
        connect_allowed_to(APP, &transports(), c(Some(route::DIRECT)), clearnet, 443),
        cfg!(feature = "direct-route")
    );
    // The port of Only the relay at the address of the relay is ever set apart.
    assert!(!connect_allowed_to(APP, &transports(), c(off), MIRROR, 8081));
    assert!(!connect_allowed_to(APP, &transports(), c(off), clearnet, 8080));
}

#[cfg(not(feature = "dev-mirror"))]
#[test]
fn a_release_gate_refuses_the_dev_mirror_off_direct() {
    let off = Some(route::DIRECT.wrapping_add(1));
    assert!(!connect_allowed_to(APP, &transports(), c(off), MIRROR, 8080));
    assert!(!connect_allowed_to(APP, &transports(), c(None), MIRROR, 8080));
}

#[cfg(feature = "dev-mirror")]
#[test]
fn a_development_gate_answers_the_dev_mirror_off_direct() {
    let off = Some(route::DIRECT.wrapping_add(1));
    assert!(connect_allowed_to(APP, &transports(), c(off), MIRROR, 8080));
}
