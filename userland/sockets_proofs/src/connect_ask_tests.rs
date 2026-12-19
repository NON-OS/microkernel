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

//! Every connect handler asks the route before it reaches a transport, and
//! the one stream net.sockets lets leave directly off Direct, in a devnet
//! build alone, is to the RPC of the local test chain.

const CONNECT: &str =
    include_str!("../../capsule_net_sockets/src/server/handlers/connect/handle.rs");
const CONNECT_NB: &str =
    include_str!("../../capsule_net_sockets/src/server/handlers/connect/handle_nb.rs");
const CONNECT_HOST: &str =
    include_str!("../../capsule_net_sockets/src/server/handlers/connect/handle_host.rs");
const CHOSEN: &str = include_str!("../../capsule_net_sockets/src/server/handlers/route_chosen.rs");
const CARGO: &str = include_str!("../../capsule_net_sockets/Cargo.toml");

fn at(src: &str, needle: &str) -> usize {
    src.find(needle).unwrap_or_else(|| panic!("{needle} is gone"))
}

#[test]
fn only_a_devnet_build_lets_the_local_chain_stream_leave_directly() {
    let branch = "#[cfg(feature = \"devnet\")]\n    if stream && !mixnet && dest.is_some_and(|ip| nonos_route_link::is_devnet_rpc_at(ip, port)) {\n        return Way::Direct;\n    }";
    assert!(
        at(CHOSEN, branch)
            < at(CHOSEN, "let way = addr_route(mixnet, stream, dest, || direct_chosen(pid));")
    );
    assert!(CARGO.contains("devnet = [\"nonos_route_link/devnet\"]"));
    assert!(!CARGO.contains("default = ["), "no build turns it on by default");
}

#[test]
fn every_connect_asks_before_it_reaches_a_transport() {
    let ask =
        "connect_way(pid, sock.kind == Kind::Mixnet, sock.kind == Kind::Stream, Some(ip), port)";
    assert!(at(CONNECT, ask) < at(CONNECT, "update_stream::update_stream("));
    assert!(at(CONNECT, ask) < at(CONNECT, "update_datagram::update_datagram("));
    assert!(at(CONNECT_NB, ask) < at(CONNECT_NB, "update_stream_nb::update_stream_nb("));
    assert!(at(CONNECT_NB, ask) < at(CONNECT_NB, "update_datagram::update_datagram("));
    let by_name =
        "connect_way(pid, kind == Kind::Mixnet, kind == Kind::Stream, parse_ipv4(host), port)";
    assert!(at(CONNECT_HOST, by_name) < at(CONNECT_HOST, "dns::resolve_a("));
    assert!(at(CONNECT_HOST, by_name) < at(CONNECT_HOST, "finish_host::finish("));
}
