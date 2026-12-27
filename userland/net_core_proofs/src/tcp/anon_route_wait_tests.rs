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

//! net.anon waits for the chosen route on its own reading of it
//! (capsule_net_anon manager/route_wait_rule.rs): it must call a route its
//! own exactly when net.core lets it open a connection on it, or it would
//! wait on a route that lets it through, or dial into one that refuses it.
//! The rule and the gate as they ship, over every choice this build maps.

use super::listeners::gate::{carrier, connect_allowed};
use crate::anon_route_wait_rule as route_wait_rule;
use nonos_policy_proto::route;

const NYM: u32 = 41;
const ANON: u32 = 42;

#[test]
fn net_anon_waits_exactly_where_the_gate_refuses_it() {
    let bytes = [route::NYM, route::TOR, route::DIRECT, route::DIRECT.wrapping_add(0x40)];
    for byte in bytes {
        let chosen = crate::route_choice::choice(Some(byte)).choice;
        let gate = connect_allowed(ANON, &carrier(chosen, Some(NYM), Some(ANON)), chosen);
        let rule = route_wait_rule::carries(
            chosen == crate::route_choice::Choice::Tor,
            chosen.is_direct(),
        );
        assert_eq!(rule, gate, "{chosen:?} from byte {byte}");
    }
}

#[test]
fn the_route_refusal_is_the_one_net_tcp_sends() {
    assert_eq!(route_wait_rule::ROUTE_REFUSED, crate::protocol::tcp::E_REFUSED);
}
