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

//! Why a stream connect failed, as the caller hears it: net.tcp refusing it
//! for the route is EACCES (ROUTE_REFUSED), a peer that reset the SYN is
//! ECONNREFUSED (CONN_REFUSED), and a deadline that passed or a connection
//! net.tcp no longer knows stays NO_TRANSPORT, ENOTCONN to a connect, the
//! one status for it every runtime already reads. start, advance and the
//! nonblocking connect run as they ship, with net.core played by the shim.

use nonos_libc::{serial, set_responder, take_replies};

use super::super::update_stream_nb::update_stream_nb;
use super::advance::advance;
use super::start::start;
use super::table::{Pending, PENDING};
use crate::protocol::{E_CONN_REFUSED, E_NO_TRANSPORT, E_ROUTE_REFUSED, OP_CONNECT, OP_CONNECT_NB};
use crate::server::parse_req::Request;
use crate::sockets::SocketKey;

const NTCP: u32 = 0x4E54_4350;
const ESTABLISHED: u8 = 3;
const SYN_SENT: u8 = 2;
const CLOSED: u8 = 0xFF;

/// net.core answering CONNECT with `connect` (0 hands out transport 900),
/// and STATE with `state`, or with `gone` as its status when set.
fn net_core(connect: u16, state: u8, gone: Option<u16>) {
    set_responder(move |_ep, req| {
        let op = u16::from_le_bytes([req[6], req[7]]);
        let (status, body): (u16, Vec<u8>) = match op {
            3 if connect != 0 => (connect, vec![]),
            3 => (0, 900u32.to_le_bytes().to_vec()),
            9 => gone.map_or((0, vec![state]), |e| (e, vec![])),
            _ => (0, vec![]),
        };
        let mut r = vec![0u8; 20];
        r[0..4].copy_from_slice(&NTCP.to_le_bytes());
        r[4..6].copy_from_slice(&1u16.to_le_bytes());
        r[6..8].copy_from_slice(&op.to_le_bytes());
        r[8..10].copy_from_slice(&status.to_le_bytes());
        r[16..20].copy_from_slice(&(body.len() as u32).to_le_bytes());
        r.extend_from_slice(&body);
        r
    });
}

/// The status of the one answer the caller got, to `op`.
fn heard_to(op: u16) -> u16 {
    let r = take_replies();
    assert_eq!(r.len(), 1, "one answer to the connect");
    let b = &r[0].bytes;
    assert_eq!(u16::from_le_bytes([b[6], b[7]]), op);
    u16::from_le_bytes([b[8], b[9]])
}

fn heard() -> u16 {
    heard_to(OP_CONNECT)
}

/// A nonblocking connect net.tcp answered `connect` for.
fn started_nb(connect: u16) -> u16 {
    net_core(connect, SYN_SENT, None);
    let _ = take_replies();
    let req = Request { op: OP_CONNECT_NB, request_id: 9 };
    let key = SocketKey { pid: 82, handle: 1 };
    update_stream_nb(82, OP_CONNECT_NB, &req, key, [10, 0, 2, 2], 18082, &mut [0u8; 64]);
    heard_to(OP_CONNECT_NB)
}

fn started(connect: u16) -> u16 {
    PENDING.lock().clear();
    net_core(connect, SYN_SENT, None);
    let _ = take_replies();
    let req = Request { op: OP_CONNECT, request_id: 7 };
    start(
        80,
        OP_CONNECT,
        &req,
        SocketKey { pid: 80, handle: 1 },
        [10, 0, 2, 2],
        18082,
        &mut [0u8; 64],
    );
    assert!(PENDING.lock().is_empty(), "a connect that never started waits for nothing");
    heard()
}

fn settled(state: u8, gone: Option<u16>, deadline_ms: i64) -> u16 {
    PENDING.lock().clear();
    net_core(0, state, gone);
    let _ = take_replies();
    PENDING.lock().push(Pending {
        ipc: 9100,
        op: OP_CONNECT,
        request_id: 8,
        key: SocketKey { pid: 81, handle: 1 },
        transport: 900,
        ip: [10, 0, 2, 2],
        port: 18082,
        deadline_ms,
    });
    advance(&mut [0u8; 64]);
    assert!(PENDING.lock().is_empty(), "the connect was answered");
    heard()
}

#[test]
fn a_connect_the_route_refuses_is_said_as_refused_by_the_route() {
    let _s = serial();
    assert_eq!(started(14), E_ROUTE_REFUSED);
}

#[test]
fn a_connect_net_tcp_could_not_start_otherwise_stays_not_connected() {
    let _s = serial();
    for status in [5, 12, 13, 15, 16] {
        assert_eq!(started(status), E_NO_TRANSPORT, "net.tcp status {status}");
    }
}

#[test]
fn a_peer_that_reset_the_syn_is_a_refused_connection() {
    let _s = serial();
    assert_eq!(settled(CLOSED, None, i64::MAX), E_CONN_REFUSED);
}

#[test]
fn a_deadline_that_passed_or_a_lost_connection_stays_not_connected() {
    let _s = serial();
    assert_eq!(settled(SYN_SENT, None, i64::MIN / 2), E_NO_TRANSPORT, "deadline");
    assert_eq!(settled(ESTABLISHED, Some(12), i64::MAX), E_NO_TRANSPORT, "net.tcp lost it");
}

#[test]
fn a_nonblocking_connect_says_the_same_as_a_blocking_one() {
    let _s = serial();
    assert_eq!(started_nb(14), E_ROUTE_REFUSED);
    for status in [5, 12, 15] {
        assert_eq!(started_nb(status), E_NO_TRANSPORT, "net.tcp status {status}");
    }
}
