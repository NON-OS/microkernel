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

//! net.sockets' POLL, end to end through its own handler and its own calls
//! into net.core, with net.core played by the shim's responder. Each test
//! checks the frame net.sockets sent and the byte it answered.

use std::sync::{Arc, Mutex};

use nonos_libc::{serial, set_responder, take_replies};

use crate::fresh_table::fresh;
use crate::protocol::{E_NOT_CONNECTED, E_NO_HANDLE, E_NO_TRANSPORT, E_OK, OP_POLL};
use crate::server::handlers::poll::handle;
use crate::server::parse_req::Request;
use crate::sockets::{Kind, LocalAddr4, SocketKey, SOCKETS};

const NTCP: u32 = 0x4E54_4350;
const NUDP: u32 = 0x4E55_4450;

/// What net.sockets sent: magic, op, body.
type Seen = Arc<Mutex<Vec<(u32, u16, Vec<u8>)>>>;

/// Play net.core: answer `op` on `magic` with `errno` and `payload`, and
/// keep every frame net.sockets sent.
fn net_core(answer: Vec<(u32, u16, u16, Vec<u8>)>) -> Seen {
    let seen: Seen = Arc::new(Mutex::new(Vec::new()));
    let keep = Arc::clone(&seen);
    set_responder(move |_endpoint, req| {
        let magic = u32::from_le_bytes([req[0], req[1], req[2], req[3]]);
        let op = u16::from_le_bytes([req[6], req[7]]);
        keep.lock().unwrap().push((magic, op, req[20..].to_vec()));
        let (errno, payload) = answer
            .iter()
            .find(|(m, o, _, _)| *m == magic && *o == op)
            .map(|(_, _, e, p)| (*e, p.clone()))
            .unwrap_or((3, Vec::new()));
        let mut r = vec![0u8; 20 + payload.len()];
        r[0..4].copy_from_slice(&magic.to_le_bytes());
        r[4..6].copy_from_slice(&1u16.to_le_bytes());
        r[6..8].copy_from_slice(&op.to_le_bytes());
        r[8..10].copy_from_slice(&errno.to_le_bytes());
        r[16..20].copy_from_slice(&(payload.len() as u32).to_le_bytes());
        r[20..].copy_from_slice(&payload);
        r
    });
    seen
}

/// Ask net.sockets to POLL `handle` as `pid`; the errno and byte it answered.
fn poll_as(pid: u32, socket: u32) -> (u16, Option<u8>) {
    let _ = take_replies();
    let mut tx = [0u8; 64];
    handle(pid, &Request { op: OP_POLL, request_id: 7 }, &socket.to_le_bytes(), &mut tx);
    let r = take_replies();
    assert_eq!(r.len(), 1, "one answer per POLL");
    let b = &r[0].bytes;
    let errno = u16::from_le_bytes([b[8], b[9]]);
    let len = u32::from_le_bytes([b[16], b[17], b[18], b[19]]);
    (errno, (len == 1).then(|| b[20]))
}

fn bound_datagram(pid: u32, port: u16) -> SocketKey {
    let key = SOCKETS.open(pid, Kind::Datagram).expect("a socket");
    SOCKETS.with(key, |s| s.local = Some(LocalAddr4 { port })).expect("held");
    key
}

/// The change: a bound datagram socket answers net.core's UDP bits, asked
/// for by its own port, where it used to answer NOT_CONNECTED.
#[test]
fn a_bound_datagram_socket_answers_net_cores_udp_bits() {
    let _t = fresh();
    let _s = serial();
    let seen = net_core(vec![(NUDP, 6, 0, vec![0x03])]);
    let key = bound_datagram(61, 5353);
    assert_eq!(poll_as(61, key.handle), (E_OK, Some(0x03)));
    let sent = seen.lock().unwrap().clone();
    assert_eq!(sent, vec![(NUDP, 6, 5353u16.to_le_bytes().to_vec())]);
}

/// Writable only: nothing waiting is an answer, not an error.
#[test]
fn a_quiet_datagram_socket_is_writable_only() {
    let _t = fresh();
    let _s = serial();
    let _seen = net_core(vec![(NUDP, 6, 0, vec![0x02])]);
    let key = bound_datagram(62, 4000);
    assert_eq!(poll_as(62, key.handle), (E_OK, Some(0x02)));
}

/// Unbound, there is no port to be ready on: the same answer RECV gives,
/// and net.core is not asked.
#[test]
fn an_unbound_datagram_socket_is_not_connected_and_asks_nothing() {
    let _t = fresh();
    let _s = serial();
    let seen = net_core(vec![]);
    let key = SOCKETS.open(63, Kind::Datagram).expect("a socket");
    assert_eq!(poll_as(63, key.handle), (E_NOT_CONNECTED, None));
    assert!(seen.lock().unwrap().is_empty());
}

/// net.core refusing the port (not bound there, or not this caller's)
/// reaches the client as a transport failure, never as bits.
#[test]
fn net_core_refusing_the_port_is_a_transport_failure() {
    let _t = fresh();
    let _s = serial();
    let _seen = net_core(vec![(NUDP, 6, 5, vec![])]);
    let key = bound_datagram(64, 7000);
    assert_eq!(poll_as(64, key.handle), (E_NO_TRANSPORT, None));
}

/// A reply claiming more than the one byte asked for is refused, not
/// copied past the buffer or half believed.
#[test]
fn an_oversized_udp_answer_is_refused() {
    let _t = fresh();
    let _s = serial();
    let _seen = net_core(vec![(NUDP, 6, 0, vec![0x01, 0x02])]);
    let key = bound_datagram(65, 7001);
    assert_eq!(poll_as(65, key.handle), (E_NO_TRANSPORT, None));
}

/// Streams are unchanged: their poll still goes to net.tcp by transport
/// handle, and a listener's handle is passed through the same way.
#[test]
fn a_stream_still_polls_net_tcp_by_its_transport_handle() {
    let _t = fresh();
    let _s = serial();
    let seen = net_core(vec![(NTCP, 10, 0, vec![0x05])]);
    let key = SOCKETS.open(66, Kind::Stream).expect("a socket");
    SOCKETS.with(key, |s| s.transport_handle = 41).expect("held");
    assert_eq!(poll_as(66, key.handle), (E_OK, Some(0x05)));
    let sent = seen.lock().unwrap().clone();
    assert_eq!(sent, vec![(NTCP, 10, 41u32.to_le_bytes().to_vec())]);
}

/// A handle that is not the caller's is never polled for it.
#[test]
fn another_callers_socket_is_no_handle() {
    let _t = fresh();
    let _s = serial();
    let seen = net_core(vec![(NUDP, 6, 0, vec![0x03])]);
    let key = bound_datagram(67, 7002);
    assert_eq!(poll_as(68, key.handle), (E_NO_HANDLE, None));
    assert!(seen.lock().unwrap().is_empty());
}

/// A body too short to hold a handle is refused before anything is looked up.
#[test]
fn a_short_body_is_refused() {
    let _t = fresh();
    let _s = serial();
    let _ = take_replies();
    let mut tx = [0u8; 64];
    handle(69, &Request { op: OP_POLL, request_id: 8 }, &[1, 2, 3], &mut tx);
    let r = take_replies();
    assert_eq!(u16::from_le_bytes([r[0].bytes[8], r[0].bytes[9]]), crate::protocol::E_BAD_LEN);
}
