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

//! What the cache takes on trust and what it will not: a new address only
//! from a packet it asked for or one asking for us, and never a second MAC
//! for an address it holds.

use super::packet::{OPER_REPLY, OPER_REQUEST};
use super::{on_inbound, Cache};
use crate::arp_learn_tests::{packet, US};

const PEER_MAC: [u8; 6] = [2, 0, 0, 0, 0, 2];
const OTHER_MAC: [u8; 6] = [2, 0, 0, 0, 0, 3];
const PEER_IP: [u8; 4] = [10, 0, 2, 2];
const THIRD_IP: [u8; 4] = [10, 0, 2, 3];

#[test]
fn a_reply_nobody_asked_for_teaches_nothing() {
    let mut c = Cache::new();
    on_inbound(&US, &mut c, &packet(OPER_REPLY, PEER_MAC, PEER_IP, US.ipv4));
    assert_eq!(c.lookup(&PEER_IP), None);
}

#[test]
fn a_reply_to_our_request_is_learned_once() {
    let mut c = Cache::new();
    c.note_pending(PEER_IP);
    on_inbound(&US, &mut c, &packet(OPER_REPLY, PEER_MAC, PEER_IP, US.ipv4));
    assert_eq!(c.lookup(&PEER_IP), Some(PEER_MAC));
    assert!(!c.is_pending(PEER_IP), "the request it answered is closed");
}

#[test]
fn a_request_for_another_host_teaches_nothing() {
    let mut c = Cache::new();
    let reply = on_inbound(&US, &mut c, &packet(OPER_REQUEST, PEER_MAC, PEER_IP, THIRD_IP));
    assert!(reply.is_none(), "not ours to answer");
    assert_eq!(c.lookup(&PEER_IP), None);
}

#[test]
fn an_address_held_is_never_moved_to_another_mac() {
    let mut c = Cache::new();
    on_inbound(&US, &mut c, &packet(OPER_REQUEST, PEER_MAC, PEER_IP, US.ipv4));
    assert_eq!(c.lookup(&PEER_IP), Some(PEER_MAC));
    on_inbound(&US, &mut c, &packet(OPER_REQUEST, OTHER_MAC, PEER_IP, US.ipv4));
    c.note_pending(PEER_IP);
    on_inbound(&US, &mut c, &packet(OPER_REPLY, OTHER_MAC, PEER_IP, US.ipv4));
    assert_eq!(c.lookup(&PEER_IP), Some(PEER_MAC), "neither a request nor a reply rebinds it");
}
