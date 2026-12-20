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

//! The RPC of the local test chain, reached directly off the Direct route
//! by a devnet build alone, as the dev-mirror relay is by a dev-mirror one:
//! the connect is let through, and the connection it opened stays on any
//! route. A connection a listener took, or one to any other address or
//! port, is held to the route; a release gate knows no such address.

use super::listeners::gate::{conn_may_stay_to, connect_allowed_to};
use nonos_policy_proto::route;
use smoltcp::wire::{IpAddress, Ipv4Address};

const APP: u32 = 77;
const CARRIERS: [Option<u32>; 2] = [Some(41), Some(42)];
const CHAIN: IpAddress = IpAddress::Ipv4(Ipv4Address::new(10, 0, 2, 100));

fn off() -> crate::route_choice::Choice {
    crate::route_choice::choice(Some(route::DIRECT.wrapping_add(1))).choice
}

#[cfg(feature = "devnet")]
#[test]
fn a_devnet_gate_lets_the_local_chain_through_and_keeps_it() {
    assert!(connect_allowed_to(APP, &CARRIERS, off(), CHAIN, 443));
    assert!(conn_may_stay_to(APP, false, &CARRIERS, off(), Some((CHAIN, 443))));
}

#[test]
fn no_gate_lets_another_port_address_or_a_taken_connection_through() {
    let near = IpAddress::Ipv4(Ipv4Address::new(10, 0, 2, 101));
    for (addr, port) in [(CHAIN, 80), (CHAIN, 8545), (near, 443)] {
        assert!(!connect_allowed_to(APP, &CARRIERS, off(), addr, port), "{addr}:{port}");
        assert!(!conn_may_stay_to(APP, false, &CARRIERS, off(), Some((addr, port))));
    }
    assert!(!conn_may_stay_to(APP, true, &CARRIERS, off(), Some((CHAIN, 443))), "taken");
    assert!(!conn_may_stay_to(APP, false, &CARRIERS, off(), None), "no far end");
}

#[cfg(not(feature = "devnet"))]
#[test]
fn a_release_gate_holds_the_local_chain_to_the_route() {
    assert!(!connect_allowed_to(APP, &CARRIERS, off(), CHAIN, 443));
    assert!(!conn_may_stay_to(APP, false, &CARRIERS, off(), Some((CHAIN, 443))));
}

#[test]
fn the_address_is_the_one_the_clients_dial() {
    let link = include_str!("../../../nonos_route_link/src/devnet.rs");
    let IpAddress::Ipv4(at) = CHAIN;
    assert!(link.contains(&format!("pub const DEVNET_RPC_AT: &str = \"{at}\";")));
    assert!(link.contains("pub const DEVNET_RPC_PORT: u16 = 443;"));
}
