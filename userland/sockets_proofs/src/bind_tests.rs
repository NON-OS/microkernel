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
//! BIND through net.sockets' own handler, with net.core UDP service
//! played by the shim: a datagram socket bound to port 0 gets a free port
//! from the dynamic range, net.core judging each try; any other port is
//! asked for as given; a mixnet socket may not ask for port 0.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use nonos_libc::{serial, set_responder, take_replies};

use crate::fresh_table::fresh;
use crate::protocol::{E_ALREADY_BOUND, E_BAD_ADDR, E_NO_TRANSPORT, E_OK, OP_BIND};
use crate::server::handlers::bind::handle;
use crate::server::handlers::ephemeral::{candidate, FIRST, SPAN, TRIES};
use crate::server::parse_req::Request;
use crate::sockets::{Kind, SocketKey, SOCKETS};

const NUDP: u32 = 0x4E55_4450;

/// the UDP BIND of the net.core: refuses every port in `taken`, and keeps each port
/// it was asked for.
fn net_core(taken: HashSet<u16>) -> Arc<Mutex<Vec<u16>>> {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let keep = Arc::clone(&asked);
    set_responder(move |_ep, req| {
        let magic = u32::from_le_bytes([req[0], req[1], req[2], req[3]]);
        let op = u16::from_le_bytes([req[6], req[7]]);
        let port = u16::from_le_bytes([req[20], req[21]]);
        if magic == NUDP && op == 2 {
            keep.lock().unwrap().push(port);
        }
        let errno: u16 = if taken.contains(&port) { 5 } else { 0 };
        let mut r = vec![0u8; 20];
        r[0..4].copy_from_slice(&magic.to_le_bytes());
        r[4..6].copy_from_slice(&1u16.to_le_bytes());
        r[6..8].copy_from_slice(&op.to_le_bytes());
        r[8..10].copy_from_slice(&errno.to_le_bytes());
        r
    });
    asked
}

pub(crate) fn bind_as(pid: u32, handle_no: u32, port: u16) -> u16 {
    bind_to(pid, handle_no, [0, 0, 0, 0], port)
}

/// A BIND of `pid` socket `handle_no` to `ip`:`port`, its status.
pub(crate) fn bind_to(pid: u32, handle_no: u32, ip: [u8; 4], port: u16) -> u16 {
    let _ = take_replies();
    let mut body = [0u8; 10];
    body[0..4].copy_from_slice(&handle_no.to_le_bytes());
    body[4..8].copy_from_slice(&ip);
    body[8..10].copy_from_slice(&port.to_le_bytes());
    let mut tx = [0u8; 64];
    handle(pid, &Request { op: OP_BIND, request_id: 3 }, &body, &mut tx);
    let r = take_replies();
    assert_eq!(r.len(), 1);
    u16::from_le_bytes([r[0].bytes[8], r[0].bytes[9]])
}

pub(crate) fn local(key: SocketKey) -> Option<u16> {
    SOCKETS.with(key, |s| s.local.map(|l| l.port)).flatten()
}

#[test]
fn a_datagram_socket_bound_to_port_zero_gets_a_free_dynamic_port() {
    let _t = fresh();
    let _s = serial();
    let asked = net_core(HashSet::new());
    let key = SOCKETS.open(80, Kind::Datagram).unwrap();
    assert_eq!(bind_as(80, key.handle, 0), E_OK);
    let port = local(key).expect("bound");
    assert!(port >= FIRST, "{port} is in the dynamic range");
    assert_eq!(asked.lock().unwrap().as_slice(), &[port], "net.core was asked for it");
    assert_eq!(bind_as(80, key.handle, 0), E_ALREADY_BOUND);
}

#[test]
fn a_port_net_core_refuses_is_passed_over_for_the_next() {
    let _t = fresh();
    let _s = serial();
    // Take a port to learn where the search stands, then refuse the next two.
    let probe = net_core(HashSet::new());
    let first = SOCKETS.open(81, Kind::Datagram).unwrap();
    bind_as(81, first.handle, 0);
    let at = probe.lock().unwrap()[0];
    let next = |k: u16| FIRST + (at - FIRST + k) % SPAN;
    let asked = net_core([next(1), next(2)].into_iter().collect());
    let key = SOCKETS.open(81, Kind::Datagram).unwrap();
    assert_eq!(bind_as(81, key.handle, 0), E_OK);
    assert_eq!(local(key), Some(next(3)));
    assert_eq!(asked.lock().unwrap().as_slice(), &[next(1), next(2), next(3)]);
}

#[test]
fn a_full_table_is_given_up_on_after_a_bounded_search() {
    let _t = fresh();
    let _s = serial();
    let all: HashSet<u16> = (FIRST..=u16::MAX).collect();
    let asked = net_core(all);
    let key = SOCKETS.open(82, Kind::Datagram).unwrap();
    assert_eq!(bind_as(82, key.handle, 0), E_NO_TRANSPORT);
    assert_eq!(asked.lock().unwrap().len(), usize::from(TRIES));
    assert_eq!(local(key), None, "nothing bound");
}

#[test]
fn a_named_port_is_asked_for_as_given_and_a_mixnet_may_not_ask_for_zero() {
    let _t = fresh();
    let _s = serial();
    let asked = net_core(HashSet::new());
    let key = SOCKETS.open(83, Kind::Datagram).unwrap();
    assert_eq!(bind_as(83, key.handle, 5353), E_OK);
    assert_eq!(local(key), Some(5353));
    let mixnet = SOCKETS.open(83, Kind::Mixnet).unwrap();
    assert_eq!(bind_as(83, mixnet.handle, 0), E_BAD_ADDR);
    assert_eq!(asked.lock().unwrap().as_slice(), &[5353]);
}

#[test]
fn the_candidates_cover_the_dynamic_range_and_wrap() {
    assert_eq!(candidate(0, 0), FIRST);
    assert_eq!(candidate(SPAN - 1, 0), u16::MAX);
    assert_eq!(candidate(SPAN - 1, 1), FIRST);
    let all: HashSet<u16> = (0..SPAN).map(|i| candidate(0, i)).collect();
    assert_eq!(all.len(), usize::from(SPAN));
}
