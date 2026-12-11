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
//! Where a connect by address goes, as net.sockets holds it
//! (handlers/addr_route.rs): its own transport only on Direct, a stream
//! through a tunnel off Direct, and a datagram socket refused off Direct.
//! Every connect handler asks before it reaches net.tcp or net.udp.

use crate::protocol::E_NO_TRANSPORT;
use crate::server::handlers::addr_route::{addr_route, Way};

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
fn on_direct_every_socket_uses_its_own_transport() {
    for stream in [false, true] {
        assert_eq!(addr_route(false, stream, || true), Way::Direct);
    }
}

#[test]
fn off_direct_a_stream_is_tunnelled_and_a_datagram_refused() {
    assert_eq!(addr_route(false, true, || false), Way::Tunnel);
    assert_eq!(addr_route(false, false, || false), Way::Refused(E_NO_TRANSPORT));
}

#[test]
fn a_mixnet_connect_never_asks_the_route() {
    assert_eq!(addr_route(true, false, || panic!("asked")), Way::Direct);
}

#[test]
fn every_connect_asks_before_it_reaches_a_transport() {
    let ask = "connect_way(sock.kind == Kind::Mixnet, sock.kind == Kind::Stream)";
    assert!(at(CONNECT, ask) < at(CONNECT, "update_stream::update_stream("));
    assert!(at(CONNECT, ask) < at(CONNECT, "update_datagram::update_datagram("));
    assert!(at(CONNECT_NB, ask) < at(CONNECT_NB, "update_stream_nb::update_stream_nb("));
    assert!(at(CONNECT_NB, ask) < at(CONNECT_NB, "update_datagram::update_datagram("));
    let by_name = "connect_way(kind == Kind::Mixnet, kind == Kind::Stream)";
    assert!(at(CONNECT_HOST, by_name) < at(CONNECT_HOST, "dns::resolve_a("));
    assert!(at(CONNECT_HOST, by_name) < at(CONNECT_HOST, "finish_host::finish("));
}

#[test]
fn a_tunnel_by_name_carries_the_name_and_never_asks_net_dns() {
    let tunnel =
        at(CONNECT_HOST, "tunnel_connect(pid, op, req, key, host, ip, port, blocking, tx)");
    assert!(tunnel < at(CONNECT_HOST, "dns::resolve_a("));
    // Both forms take the same path: the blocking one waits for the tunnel.
    assert!(CONNECT_HOST.contains("connect_host(pid, OP_CONNECT_HOST, req, body, tx)"));
    assert!(CONNECT_HOST.contains("connect_host(pid, OP_CONNECT_HOST_NB, req, body, tx)"));
    assert!(CONNECT_HOST.contains("let blocking = op == OP_CONNECT_HOST;"));
}

#[test]
fn the_route_is_the_persons_choice_and_a_refusal_is_said() {
    assert!(CHOSEN.contains("addr_route(mixnet, stream, direct_chosen)"));
    assert!(CHOSEN.contains("[SOCKETS] connect refused"));
}
