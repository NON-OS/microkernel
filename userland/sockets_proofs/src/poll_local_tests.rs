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

//! POLL on what this service holds itself: a looped or tunnelled stream
//! answers its own level without asking net.core, and a loopback datagram
//! waiting makes a datagram socket readable whatever net.core says.

use std::sync::{Arc, Mutex};

use nonos_libc::{serial, set_responder, take_replies};

use crate::fresh_table::fresh;
use crate::loopback::dgram::deliver;
use crate::protocol::{E_OK, OP_POLL};
use crate::server::handlers::poll::handle;
use crate::server::parse_req::Request;
use crate::sockets::{Kind, LocalAddr4, SOCKETS};

/// Play net.core with a UDP POLL answer of `bits`, counting every call.
fn net_core(bits: u8) -> Arc<Mutex<usize>> {
    let calls = Arc::new(Mutex::new(0));
    let keep = Arc::clone(&calls);
    set_responder(move |_, req| {
        *keep.lock().unwrap() += 1;
        let mut r = vec![0u8; 21];
        r[0..8].copy_from_slice(&req[0..8]);
        r[16] = 1;
        r[20] = bits;
        r
    });
    calls
}

fn poll_as(pid: u32, socket: u32) -> (u16, Option<u8>) {
    let _ = take_replies();
    let mut tx = [0u8; 64];
    handle(pid, &Request { op: OP_POLL, request_id: 7 }, &socket.to_le_bytes(), &mut tx);
    let r = take_replies();
    let b = &r[0].bytes;
    let len = u32::from_le_bytes([b[16], b[17], b[18], b[19]]);
    (u16::from_le_bytes([b[8], b[9]]), (len == 1).then(|| b[20]))
}

#[test]
fn a_looped_stream_answers_its_own_level_and_asks_nothing() {
    let _t = fresh();
    let _s = serial();
    let calls = net_core(0);
    for (tunnel, looped) in [(false, true), (true, false)] {
        let key = SOCKETS.open(71, Kind::Stream).expect("a socket");
        SOCKETS.with(key, |s| {
            s.tunnel = tunnel;
            s.looped = looped;
            s.tunnel_level = 0x03;
        });
        assert_eq!(poll_as(71, key.handle), (E_OK, Some(0x03)));
    }
    assert_eq!(*calls.lock().unwrap(), 0, "net.core is not asked");
}

#[test]
fn a_loopback_datagram_waiting_is_readable() {
    let _t = fresh();
    let _s = serial();
    let _calls = net_core(0x02);
    let key = SOCKETS.open(72, Kind::Datagram).expect("a socket");
    SOCKETS.with(key, |s| {
        s.local = Some(LocalAddr4 { port: 41000 });
        s.bound = true;
    });
    assert_eq!(poll_as(72, key.handle), (E_OK, Some(0x02)), "writable only");
    assert!(deliver(72, 50000, 41000, b"x"));
    assert_eq!(poll_as(72, key.handle), (E_OK, Some(0x03)), "and now readable");
}
