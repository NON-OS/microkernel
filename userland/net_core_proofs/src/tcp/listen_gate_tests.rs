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

use super::listeners::gate::{accept_allowed, listen_allowed, listeners_may_stay};
use nonos_policy_proto::route;

/// The choice a stored byte maps to, as the gates take it.
fn c(stored: Option<u8>) -> crate::route_choice::Choice {
    crate::route_choice::choice(stored).choice
}

const SOCKETS: u32 = 31;

#[test]
fn net_sockets_on_direct_may_listen() {
    // Only a build with Direct allows it; a release build reads the
    // Direct byte as the Nym mixnet.
    assert_eq!(
        listen_allowed(SOCKETS, Some(SOCKETS), c(Some(route::DIRECT))),
        cfg!(feature = "direct-route")
    );
}

#[test]
fn any_other_sender_is_refused_whatever_the_route() {
    for sender in [0, 1, SOCKETS - 1, SOCKETS + 1, u32::MAX] {
        assert!(!listen_allowed(sender, Some(SOCKETS), c(Some(route::DIRECT))), "pid {sender}");
    }
}

#[test]
fn no_net_sockets_registered_refuses_everyone() {
    assert!(!listen_allowed(SOCKETS, None, c(Some(route::DIRECT))));
    assert!(!listen_allowed(0, Some(0), c(Some(route::DIRECT))), "pid 0 is no registration");
}

#[test]
fn every_route_but_direct_and_an_unread_route_refuse() {
    for chosen in [None, Some(route::NYM), Some(route::TOR), Some(3), Some(u8::MAX)] {
        assert!(!listen_allowed(SOCKETS, Some(SOCKETS), c(chosen)), "{chosen:?}");
        assert!(!listeners_may_stay(c(chosen)), "{chosen:?}");
    }
    // Only a build with Direct allows it; a release build reads the
    // Direct byte as the Nym mixnet.
    assert_eq!(listeners_may_stay(c(Some(route::DIRECT))), cfg!(feature = "direct-route"));
}

#[test]
fn an_accept_hands_out_a_connection_only_while_direct_is_chosen() {
    // Only a build with Direct allows it; a release build reads the
    // Direct byte as the Nym mixnet.
    assert_eq!(accept_allowed(c(Some(route::DIRECT))), cfg!(feature = "direct-route"));
    for chosen in [None, Some(route::NYM), Some(route::TOR), Some(3), Some(u8::MAX)] {
        assert!(!accept_allowed(c(chosen)), "{chosen:?}");
    }
}
