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

//! Held loopback sends (capsule_net_sockets loopback/stream.rs): a send
//! that fits still waits behind one held before it, a read admits a held
//! send only once it fits whole, an end with a send held is not writable,
//! and closing an end answers its own held sends as having no transport.

use nonos_libc::{serial, take_replies};

use crate::fresh_table::fresh;
use crate::loopback::listen::{accept, connect};
use crate::loopback::rules::{STREAM_IN_MAX, WRITABLE};
use crate::loopback::stream::{close, recv, send, Owed};
use crate::loopback_stream_tests::listener;
use crate::protocol::{E_NO_TRANSPORT, E_OK};
use crate::sockets::{Kind, SocketKey, SOCKETS};

const OWED: Owed = Owed { ipc: 9, op: 7, request_id: 78 };

/// A paired client and server end, the server's queue full and `more` held.
fn held(pid: u32, port: u16) -> (SocketKey, SocketKey) {
    let l = listener(pid, port);
    let c = SOCKETS.open(pid + 1, Kind::Stream).unwrap();
    connect(c, port).unwrap();
    let s = accept(l).unwrap();
    assert_eq!(SOCKETS.with(c, |k| k.tunnel_level).unwrap() & WRITABLE, WRITABLE);
    assert_eq!(send(c, &vec![1u8; STREAM_IN_MAX], OWED), Some(E_OK));
    assert_eq!(send(c, b"more", OWED), None);
    (c, s)
}

#[test]
fn a_send_waits_behind_a_held_one_and_is_admitted_only_whole() {
    let _t = fresh();
    let _s = serial();
    let _ = take_replies();
    let (c, s) = held(210, 6010);
    let mut one = [0u8; 1];
    assert_eq!(recv(s, &mut one), Ok(1));
    assert!(take_replies().is_empty(), "four bytes do not fit in one");
    assert_eq!(SOCKETS.with(c, |k| k.tunnel_level).unwrap() & WRITABLE, 0, "a send held");
    assert_eq!(send(c, b"x", OWED), None, "fits, yet waits its turn");
    let mut rest = vec![0u8; STREAM_IN_MAX];
    assert_eq!(recv(s, &mut rest), Ok(STREAM_IN_MAX - 1));
    assert_eq!(take_replies().len(), 2, "both admitted in order");
    let mut tail = [0u8; 8];
    assert_eq!(recv(s, &mut tail), Ok(5));
    assert_eq!(&tail[..5], b"morex");
}

#[test]
fn closing_an_end_answers_its_held_sends() {
    let _t = fresh();
    let _s = serial();
    let _ = take_replies();
    let (c, _s) = held(212, 6011);
    close(c);
    let r = take_replies();
    assert_eq!(r.len(), 1, "the held send is answered");
    assert_eq!(r[0].bytes[12..16], 78u32.to_le_bytes());
    assert_eq!(r[0].bytes[8..10], E_NO_TRANSPORT.to_le_bytes());
}
