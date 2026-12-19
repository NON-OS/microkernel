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

//! A name on any socket is refused while the chosen network is not Direct,
//! and what counts as Direct: only the Direct route, never a store that does
//! not answer.

use nonos_policy_proto::route;

use super::helpers::connect_under;
use crate::protocol::E_NAME_REFUSED;
use crate::route_choice::choice;

/// Whether the stored byte reads as Direct, by the one mapping
/// net.sockets asks (nonos_route_choice).
fn is_direct(stored: Option<u8>) -> bool {
    choice(stored).choice.is_direct()
}

const HANDLE_HOST: &str =
    include_str!("../../../../../capsule_net_sockets/src/server/handlers/connect/handle_host.rs");
const ROUTE_CHOSEN: &str =
    include_str!("../../../../../capsule_net_sockets/src/server/handlers/route_chosen.rs");

#[test]
fn only_the_direct_route_is_direct() {
    // Only a build with Direct maps the Direct byte to it; a release build
    // reads it as Nym.
    assert_eq!(is_direct(Some(route::DIRECT)), cfg!(feature = "direct-route"));
    assert!(!is_direct(None), "a store that does not answer");
    for v in (0..=u8::MAX).filter(|v| *v != route::DIRECT) {
        assert!(!is_direct(Some(v)), "route {v}");
    }
    assert!(ROUTE_CHOSEN.contains("chosen_for(pid).choice.is_direct()"));
    assert!(HANDLE_HOST.contains("use super::super::route_chosen::{connect_way, direct_chosen};"));
    assert!(HANDLE_HOST.contains(
        "match host_target(kind == Kind::Mixnet, host, || direct_chosen(pid), resolve) {"
    ));
}

/// host_target is reached off Direct only by a mixnet or datagram socket: a
/// stream goes through the tunnel by name before it (connect_way). There a
/// name is refused and net.dns is never asked.
#[test]
fn a_name_reaching_host_target_off_direct_is_refused() {
    for mixnet in [false, true] {
        for host in [&b"example.com"[..], b"dl-cdn.alpinelinux.org"] {
            let (got, asked) = connect_under(false, mixnet, host, Ok([93, 184, 216, 34]));
            assert_eq!(got, Err(E_NAME_REFUSED), "mixnet={mixnet} {host:?}");
            assert_eq!(asked, 0, "net.dns was asked for {host:?} off Direct");
        }
    }
}

/// An address needs no lookup, so host_target hands it on whatever the
/// chosen network; where the connect goes was decided before it
/// (`connect_way`, sockets_proofs connect_route_tests).
#[test]
fn an_address_is_handed_on_to_the_route_check() {
    for mixnet in [false, true] {
        let (got, asked) = connect_under(false, mixnet, b"10.0.2.2", Err(7));
        assert_eq!((got, asked), (Ok([10, 0, 2, 2]), 0));
    }
    let way =
        "connect_way(pid, kind == Kind::Mixnet, kind == Kind::Stream, parse_ipv4(host), port)";
    let held = HANDLE_HOST.find(way).expect("held");
    assert!(held < HANDLE_HOST.find("host_target(").expect("host_target"));
    assert!(held < HANDLE_HOST.find("finish_host::finish(").expect("finish"));
}
