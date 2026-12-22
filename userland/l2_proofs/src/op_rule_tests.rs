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

//! The ops of net.l2 held to the stack: the MAC, the link and an ARP request
//! answer net.ip and the DHCP client alone, so no other caller learns the
//! card's address or puts a broadcast on the wire. The loop reads the rule
//! (server/runner.rs) before any handler runs.

use crate::protocol::{
    OP_ARP_RESOLVE, OP_GET_LINK, OP_GET_MAC, OP_HEALTHCHECK, OP_LIST_SENT, OP_POLL_FRAME,
    OP_SEND_FRAME, OP_SET_IP,
};
use crate::server::op_rule::{held_to, STACK};

const RUNNER: &str = include_str!("../../capsule_net_l2/src/server/runner.rs");

#[test]
fn the_mac_the_link_and_arp_are_the_stacks_alone() {
    for op in [OP_GET_MAC, OP_GET_LINK, OP_ARP_RESOLVE] {
        assert_eq!(held_to(op), Some(&STACK[..]), "op {op}");
    }
    assert_eq!(STACK, [&b"net.ip"[..], &b"net.dhcp.client"[..]]);
}

#[test]
fn the_ops_that_check_their_caller_are_left_to_their_handler() {
    for op in [OP_HEALTHCHECK, OP_SEND_FRAME, OP_POLL_FRAME, OP_SET_IP, OP_LIST_SENT, 0, 999] {
        assert_eq!(held_to(op), None, "op {op}");
    }
}

#[test]
fn the_loop_refuses_a_held_op_before_its_handler() {
    let gate = RUNNER.find("held_to(req.op)").expect("the loop reads the rule");
    let dispatch = RUNNER.find("match req.op {").expect("the dispatch");
    assert!(gate < dispatch, "the rule is read before any handler");
    assert!(RUNNER.contains("!authorized_any(sender_pid, by)"));
}
