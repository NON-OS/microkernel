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

//! A UDP port takes datagrams in from anyone and a datagram leaves in the
//! clear, so net.core binds and sends only on the Direct route: the rule over
//! every value the policy store can give, and its place before BIND and in
//! SEND, read from the source.

use nonos_policy_proto::route;

use super::route_gate::clear_send_allowed;

const DISPATCH: &str =
    include_str!("../../../capsule_net_core/src/server/handlers/udp/dispatch.rs");
const SEND: &str = include_str!("../../../capsule_net_core/src/server/handlers/udp/send.rs");
const REAP: &str = include_str!("../../../capsule_net_core/src/server/reap.rs");
const PORTS: &str = include_str!("../../../capsule_net_core/src/udp_ports.rs");

fn c(stored: Option<u8>) -> crate::route_choice::Choice {
    crate::route_choice::choice(stored).choice
}

#[test]
fn only_the_direct_route_binds_or_sends() {
    assert_eq!(clear_send_allowed(c(Some(route::DIRECT))), cfg!(feature = "direct-route"));
    assert!(!clear_send_allowed(c(None)), "a store that does not answer is not Direct");
    for v in (0..=u8::MAX).filter(|v| *v != route::DIRECT) {
        assert!(!clear_send_allowed(c(Some(v))), "route {v}");
    }
}

#[test]
fn bind_is_refused_off_direct_before_its_handler() {
    let gate = DISPATCH.find("OP_BIND if !clear_send_allowed(route()) => {");
    let refusal = DISPATCH.find("reply(sender_pid, MAGIC_NUDP, OP_BIND, E_REFUSED");
    let handler = DISPATCH.find("OP_BIND => bind::handle(");
    assert!(matches!((gate, refusal, handler), (Some(g), Some(r), Some(h)) if g < r && r < h));
}

#[test]
fn send_asks_the_gate_too() {
    let gate = SEND.find("if !clear_send_allowed(route()) {");
    let refusal = SEND.find("reply(sender_pid, MAGIC_NUDP, OP_SEND, E_REFUSED");
    assert!(matches!((gate, refusal), (Some(g), Some(r)) if g < r));
}

#[test]
fn recv_is_refused_off_direct_before_its_handler() {
    let gate = DISPATCH.find("OP_RECV if !clear_send_allowed(route()) => {");
    let refusal = DISPATCH.find("reply(sender_pid, MAGIC_NUDP, OP_RECV, E_REFUSED");
    let handler = DISPATCH.find("OP_RECV => recv::handle(");
    assert!(matches!((gate, refusal, handler), (Some(g), Some(r), Some(h)) if g < r && r < h));
}

#[test]
fn the_reap_unbinds_every_port_off_direct() {
    let chosen = REAP.find("let chosen = route();");
    let gate = REAP.find("if !clear_send_allowed(chosen) {");
    let taken = REAP.find("ports.extend(udp_ports::take_all());");
    let unbound = REAP.find("for sock_handle in ports {");
    let removed = REAP.find("sockets.remove(sock_handle);");
    assert!(matches!(
        (chosen, gate, taken, unbound, removed),
        (Some(c), Some(g), Some(t), Some(u), Some(r)) if c < g && g < t && t < u && u < r
    ));
    assert!(REAP.contains("use crate::server::handlers::udp::route_gate::clear_send_allowed;"));
    // take_all leaves no port behind: no owner counts as alive.
    assert!(PORTS.contains("TABLE.lock().take_ended(|_| false)"));
}
