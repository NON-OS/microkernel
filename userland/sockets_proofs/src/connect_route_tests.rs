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

//! A connect by address as net.sockets holds it (handlers/addr_route.rs):
//! a stream or datagram socket opens a path of its own only on Direct, and
//! every connect handler asks before it reaches net.tcp or net.udp. A
//! mixnet socket crosses the Nym mixnet and is never held.

use crate::protocol::E_NO_TRANSPORT;
use crate::server::handlers::addr_route::addr_route;

const CONNECT: &str =
    include_str!("../../capsule_net_sockets/src/server/handlers/connect/handle.rs");
const CONNECT_NB: &str =
    include_str!("../../capsule_net_sockets/src/server/handlers/connect/handle_nb.rs");
const CONNECT_HOST: &str =
    include_str!("../../capsule_net_sockets/src/server/handlers/connect/handle_host.rs");
const CHOSEN: &str = include_str!("../../capsule_net_sockets/src/server/handlers/route_chosen.rs");

fn at(src: &str, needle: &str) -> usize {
    src.find(needle).unwrap_or_else(|| panic!("{needle} is gone"))
}

#[test]
fn a_connect_off_the_direct_route_is_refused() {
    assert_eq!(addr_route(false, || true), Ok(()));
    assert_eq!(addr_route(false, || false), Err(E_NO_TRANSPORT));
}

#[test]
fn a_mixnet_connect_never_asks_the_route() {
    assert_eq!(addr_route(true, || panic!("asked")), Ok(()));
}

#[test]
fn every_connect_asks_before_it_reaches_a_transport() {
    let ask = "connect_allowed(sock.kind == Kind::Mixnet)";
    assert!(at(CONNECT, ask) < at(CONNECT, "update_stream::update_stream("));
    assert!(at(CONNECT, ask) < at(CONNECT, "update_datagram::update_datagram("));
    assert!(at(CONNECT_NB, ask) < at(CONNECT_NB, "update_stream_nb::update_stream_nb("));
    assert!(at(CONNECT_NB, ask) < at(CONNECT_NB, "update_datagram::update_datagram("));
    let by_name = "connect_allowed(kind == Kind::Mixnet)";
    assert!(at(CONNECT_HOST, by_name) < at(CONNECT_HOST, "finish_host::finish("));
}

#[test]
fn the_route_is_the_persons_choice_and_a_refusal_is_said() {
    assert!(CHOSEN.contains("addr_route(mixnet, direct_chosen)"));
    assert!(CHOSEN.contains("[SOCKETS] connect refused"));
}
