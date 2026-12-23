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

//! A new lease with a new address: net.tcp asks net.ip for its address again
//! as it runs, so a connection opened after the change leaves from the new
//! address. Before, the address was read once at start, and every connection
//! opened after a new lease sent from the old one until a reboot. A listener,
//! found by its port, answers a SYN sent to the new address as well.

use crate::peer::{fresh, request, sent, set_address, Seg, IP_PORT, LOCAL, PEER_PORT, REMOTE, SYN};
use crate::protocol::{OP_CONNECT, OP_LISTEN};
use crate::server::tick::tick;

const NEW: [u8; 4] = [10, 0, 3, 20];

/// The new lease, and a turn `after_ms` later, past net.tcp's next ask.
fn changed(after_ms: i64) {
    set_address(NEW);
    nonos_libc::advance(after_ms);
    tick();
}

#[test]
fn a_connection_after_a_new_lease_leaves_from_the_new_address() {
    let _g = fresh();
    changed(5_000);
    let mut body = REMOTE.to_vec();
    body.extend_from_slice(&PEER_PORT.to_le_bytes());
    assert_eq!(request(OP_CONNECT, &body).0, 0, "connected from the new address");
    assert!(sent().iter().all(|s| s.src == NEW));
}

#[test]
fn a_listener_answers_a_syn_to_the_new_address() {
    let _g = fresh();
    assert_eq!(request(OP_LISTEN, &8080u16.to_le_bytes()).0, 0);
    changed(10_000);
    let mut syn = Seg::from_peer(8080, 77, 0, SYN, &[]);
    syn.dst = NEW;
    crate::peer::inject(syn);
    crate::peer::drain();
    assert!(sent().iter().any(|s| s.has(SYN) && s.src == NEW), "a SYN-ACK from it");
}

/*
 * With no lease net.ip holds 0.0.0.0, and setup refused to finish until it
 * held another: net.tcp looped there, and every program that called it got
 * no answer, network or none. It now serves at once and takes the address
 * when a lease brings one.
 */
#[test]
fn net_tcp_serves_before_any_lease_and_takes_the_address_it_brings() {
    let _g = fresh();
    nonos_libc::set_service(b"net.ip", IP_PORT, IP_PORT);
    set_address([0; 4]);
    assert!(crate::setup::run().is_ok(), "no address yet is no reason to wait");
    assert_eq!(crate::state::local_ip(), [0; 4]);
    set_address(LOCAL);
    nonos_libc::advance(15_000);
    tick();
    assert_eq!(crate::state::local_ip(), LOCAL, "the lease's address");
}
