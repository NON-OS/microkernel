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
//! app holding Network cannot reach the clearnet around Nym or Anyone.

use super::listeners::gate::connect_allowed;
use nonos_policy_proto::route;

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
        assert!(connect_allowed(sender, &transports(), Some(route::DIRECT)), "pid {sender}");
    }
}

#[test]
fn off_direct_an_app_and_net_sockets_are_refused() {
    for chosen in [None, Some(route::DIRECT.wrapping_add(1)), Some(route::DIRECT.wrapping_add(2)), Some(0xFF)] {
        for sender in [APP, SOCKETS, 0, u32::MAX] {
            assert!(!connect_allowed(sender, &transports(), chosen), "pid {sender} on {chosen:?}");
        }
    }
}

#[test]
fn off_direct_the_transports_still_reach_their_entry_nodes() {
    let chosen = Some(route::DIRECT.wrapping_add(1));
    assert!(connect_allowed(NYM, &transports(), chosen));
    assert!(connect_allowed(ANON, &transports(), chosen));
}

#[test]
fn an_unregistered_transport_lets_no_one_through() {
    let chosen = Some(route::DIRECT.wrapping_add(1));
    assert!(!connect_allowed(0, &[Some(0), None], chosen), "pid 0 is no registration");
    assert!(!connect_allowed(APP, &[None, None], chosen));
}
