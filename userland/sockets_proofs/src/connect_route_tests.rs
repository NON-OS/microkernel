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
//! The connect handlers ask it first (connect_ask_tests).

use crate::protocol::{E_BAD_ADDR, E_NO_TRANSPORT};
use crate::server::handlers::addr_route::{addr_route, Way};
use crate::server::handlers::local_dest::local_only;

const CONNECT_HOST: &str =
    include_str!("../../capsule_net_sockets/src/server/handlers/connect/handle_host.rs");
const CHOSEN: &str = include_str!("../../capsule_net_sockets/src/server/handlers/route_chosen.rs");

fn at(src: &str, needle: &str) -> usize {
    src.find(needle).unwrap_or_else(|| panic!("{needle} is gone"))
}

#[test]
fn on_direct_every_socket_uses_its_own_transport() {
    for stream in [false, true] {
        assert_eq!(addr_route(false, stream, None, || true), Way::Direct);
    }
}

#[test]
fn off_direct_a_stream_is_tunnelled_and_a_datagram_refused() {
    assert_eq!(addr_route(false, true, None, || false), Way::Tunnel);
    assert_eq!(addr_route(false, false, None, || false), Way::Refused(E_NO_TRANSPORT));
}

#[test]
fn a_mixnet_connect_never_asks_the_route() {
    assert_eq!(addr_route(true, false, None, || panic!("asked")), Way::Direct);
}

#[test]
fn a_tunnel_by_name_carries_the_name_and_never_asks_net_dns() {
    let tunnel = at(CONNECT_HOST, "tunnel_connect(pid, op, req, key, Target { host, ip, port }");
    assert!(tunnel < at(CONNECT_HOST, "dns::resolve_a("));
    // Both forms take the same path: the blocking one waits for the tunnel.
    assert!(CONNECT_HOST.contains("connect_host(pid, OP_CONNECT_HOST, req, body, tx)"));
    assert!(CONNECT_HOST.contains("connect_host(pid, OP_CONNECT_HOST_NB, req, body, tx)"));
    assert!(CONNECT_HOST.contains("let blocking = op == OP_CONNECT_HOST;"));
}

#[test]
fn the_route_is_the_persons_choice_and_a_refusal_is_said() {
    assert!(CHOSEN.contains("addr_route(mixnet, stream, dest, || direct_chosen(pid))"));
    assert!(CHOSEN
        .contains("[SOCKETS] connect refused: the chosen network is not Direct, \\\nand no Tor"));
    assert!(CHOSEN.contains("[SOCKETS] connect refused"));
}

#[test]
fn off_direct_a_local_address_is_refused_not_tunnelled() {
    for ip in [[10, 0, 2, 2], [0, 0, 0, 7], [192, 168, 1, 1], [172, 20, 0, 1], [169, 254, 1, 1]] {
        assert_eq!(addr_route(false, true, Some(ip), || false), Way::Refused(E_BAD_ADDR), "{ip:?}");
        assert_eq!(addr_route(false, true, Some(ip), || true), Way::Direct, "{ip:?} on Direct");
    }
    assert_eq!(addr_route(false, true, Some([93, 184, 215, 14]), || false), Way::Tunnel);
    assert_eq!(addr_route(false, true, None, || false), Way::Tunnel, "a name is tunnelled");
}

#[test]
fn local_addresses_are_this_host_its_networks_and_the_reserved_ranges() {
    for ip in [
        [0, 0, 0, 0],
        [10, 1, 2, 3],
        [100, 64, 0, 1],
        [100, 127, 255, 255],
        [127, 0, 0, 1],
        [169, 254, 0, 1],
        [172, 16, 0, 1],
        [172, 31, 255, 255],
        [192, 168, 0, 1],
        [224, 0, 0, 1],
        [240, 0, 0, 1],
        [255, 255, 255, 255],
    ] {
        assert!(local_only(ip), "{ip:?}");
    }
    for ip in [
        [1, 1, 1, 1],
        [100, 63, 255, 255],
        [100, 128, 0, 0],
        [169, 253, 0, 1],
        [172, 15, 0, 1],
        [172, 32, 0, 1],
        [192, 167, 0, 1],
        [192, 169, 0, 1],
        [223, 255, 255, 255],
        [93, 184, 215, 14],
    ] {
        assert!(!local_only(ip), "{ip:?}");
    }
}

/* Every connection an app can ask for, by the network it leaves through:
 * on Direct its own transport; off Direct a stream through the chosen
 * network's tunnel, and nothing else at all. QUIC is a datagram socket (UDP
 * 443) and is refused off Direct like any other, since neither Tor nor the
 * Nym SOCKS carries datagrams; a mixnet socket is Nym's own and asks no
 * route here (net.core lets net.nym out on Nym alone). Only 127/8 stays on
 * the machine, whatever the network. */
#[test]
fn every_connection_leaves_only_by_the_chosen_way() {
    let public = Some([93, 184, 215, 14]);
    let local = Some([192, 168, 1, 1]);
    let here = Some([127, 0, 0, 1]);
    let named = None;
    for direct in [true, false] {
        for (kind, mixnet, stream) in [("TCP", false, true), ("UDP and QUIC", false, false)] {
            for (to, dest) in [("public", public), ("local", local), ("named", named)] {
                let way = addr_route(mixnet, stream, dest, || direct);
                let want = match (direct, stream, to) {
                    (true, _, _) => Way::Direct,
                    (false, true, "local") => Way::Refused(E_BAD_ADDR),
                    (false, true, _) => Way::Tunnel,
                    (false, false, _) => Way::Refused(E_NO_TRANSPORT),
                };
                assert_eq!(way, want, "{kind} to a {to} address, direct={direct}");
            }
            let asked = || panic!("loopback asked the route");
            assert_eq!(addr_route(mixnet, stream, here, asked), Way::Loopback, "{kind} to 127/8");
        }
        for dest in [public, local, here, named] {
            let asked = || panic!("a mixnet socket asked the route");
            assert_eq!(addr_route(true, false, dest, asked), Way::Direct, "mixnet to {dest:?}");
        }
    }
}
