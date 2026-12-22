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

//! The legacy net.ip: TCP is net.tcp's, UDP net.udp's, ICMP anyone's on the
//! Direct route alone, and nothing else, nor a poll that names no protocol,
//! is anyone's.

use super::legacy_carry::{may_carry, route_admits, PROTO_ICMP, PROTO_TCP, PROTO_UDP};

const SEND: &str = include_str!("../../../capsule_net_ip/src/server/handlers/send_packet.rs");

const TCP: Option<u32> = Some(30);
const UDP: Option<u32> = Some(31);

#[test]
fn each_transport_carries_only_its_own_protocol() {
    assert!(may_carry(Some(PROTO_TCP), 30, TCP, UDP));
    assert!(may_carry(Some(PROTO_UDP), 31, TCP, UDP));
    assert!(!may_carry(Some(PROTO_TCP), 31, TCP, UDP), "net.udp taking TCP");
    assert!(!may_carry(Some(PROTO_UDP), 30, TCP, UDP), "net.tcp taking UDP");
}

#[test]
fn any_other_process_is_refused_tcp_and_udp_but_may_ping() {
    for stranger in [0, 1, 77, u32::MAX] {
        assert!(!may_carry(Some(PROTO_TCP), stranger, TCP, UDP), "{stranger} reading TCP");
        assert!(!may_carry(Some(PROTO_UDP), stranger, TCP, UDP), "{stranger} reading UDP");
    }
    assert!(may_carry(Some(PROTO_ICMP), 77, TCP, UDP), "an echo");
}

#[test]
fn an_unregistered_transport_owns_nothing_and_pid_0_is_no_one() {
    assert!(!may_carry(Some(PROTO_TCP), 30, None, UDP));
    assert!(!may_carry(Some(PROTO_TCP), 0, Some(0), UDP), "an empty registry slot");
}

#[test]
fn other_protocols_and_a_poll_for_anything_are_refused() {
    for proto in [Some(0), Some(2), Some(41), Some(47), Some(50), Some(255), None] {
        assert!(!may_carry(proto, 30, TCP, UDP), "{proto:?}");
    }
}

/// Both handlers ask before they touch a packet.
#[test]
fn send_and_poll_ask_before_touching_a_packet() {
    let send = include_str!("../../../capsule_net_ip/src/server/handlers/send_packet.rs");
    let ask = send.find("if !carries(sender_pid, Some(protocol))").expect("send asks");
    assert!(ask < send.find("egress_send(").expect("the send"));
    let poll = include_str!("../../../capsule_net_ip/src/server/handlers/poll_packet/poll.rs");
    let ask = poll.find("if !carries(sender_pid, wanted)").expect("poll asks");
    assert!(ask < poll.find("select::queued(wanted)").expect("the take"));
}

#[test]
fn an_echo_leaves_on_the_direct_route_alone() {
    assert!(route_admits(PROTO_ICMP, true));
    assert!(!route_admits(PROTO_ICMP, false), "an echo off Direct");
    for p in [PROTO_TCP, PROTO_UDP] {
        assert!(route_admits(p, false) && route_admits(p, true), "proto {p}");
    }
}

#[test]
fn the_send_asks_the_route_before_any_packet_leaves() {
    let gate = SEND.find("route_admits(protocol,").expect("the send reads the route");
    let egress = SEND.find("egress_send(dst").expect("the egress");
    assert!(gate < egress);
    assert!(SEND.contains("nonos_route_choice::read().choice.is_direct()"));
}
