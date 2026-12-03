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
//! A socket closed or reaped while its connect waits: the blocked caller is
//! answered at once, by the kernel's id for its own call, and the half-open
//! connection under it is closed, while other sockets' connects wait on.

use nonos_libc::{serial, take_replies};

use super::cancel::cancel;
use super::cancel_fixture::{net_core, parked};
use super::table::{waiting, PENDING};
use crate::protocol::{E_NO_TRANSPORT, OP_CONNECT};
use crate::sockets::SocketKey;

#[test]
fn closing_a_socket_answers_its_waiting_connect_now_and_closes_the_connection() {
    let _s = serial();
    PENDING.lock().clear();
    let closed = net_core();
    let _ = take_replies();
    PENDING.lock().push(parked(70, 1, 501, 9001));
    PENDING.lock().push(parked(70, 2, 502, 9002));
    PENDING.lock().push(parked(71, 1, 503, 9003));

    assert_eq!(cancel(SocketKey { pid: 70, handle: 1 }), 1);
    let r = take_replies();
    assert_eq!(r.len(), 1, "one answer, to the one call waiting on it");
    assert_eq!(r[0].request, 9001, "by the kernel's id for that call");
    let b = &r[0].bytes;
    assert_eq!(u16::from_le_bytes([b[6], b[7]]), OP_CONNECT);
    assert_eq!(u16::from_le_bytes([b[8], b[9]]), E_NO_TRANSPORT);
    assert_eq!(u32::from_le_bytes([b[12], b[13], b[14], b[15]]), 41, "its request id");
    assert_eq!(closed.lock().unwrap().as_slice(), &[501], "its half-open connection closed");

    // The others wait on: another socket of the same caller, another caller.
    let left: Vec<u32> = PENDING.lock().iter().map(|p| p.transport).collect();
    assert_eq!(left, vec![502, 503]);
    assert!(waiting());
}

#[test]
fn a_socket_with_nothing_waiting_is_a_no_op() {
    let _s = serial();
    PENDING.lock().clear();
    let closed = net_core();
    let _ = take_replies();
    PENDING.lock().push(parked(72, 1, 504, 9004));
    assert_eq!(cancel(SocketKey { pid: 72, handle: 9 }), 0);
    assert_eq!(cancel(SocketKey { pid: 73, handle: 1 }), 0);
    assert!(take_replies().is_empty());
    assert!(closed.lock().unwrap().is_empty());
    assert_eq!(PENDING.lock().len(), 1);
    PENDING.lock().clear();
}
