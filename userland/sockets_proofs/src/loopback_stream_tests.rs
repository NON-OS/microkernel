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

//! Loopback streams (loopback/stream.rs, listen.rs): a connect pairs, ACCEPT
//! hands over the end of the listener, bytes go both ways with no call to any
//! service, a close or shut write half ends the stream of the peer, and a send
//! past the room of the peer waits for a read.

use nonos_libc::{serial, take_replies, take_sent};

use crate::fresh_table::fresh;
use crate::loopback::listen::{accept, close_listener, connect, listen};
use crate::loopback::rules::{FINISHED, READABLE, STREAM_IN_MAX, WRITABLE};
use crate::loopback::stream::{close, finish, recv, send, Owed};
use crate::protocol::{E_ALREADY_BOUND, E_CONN_REFUSED, E_NO_TRANSPORT, E_OK, E_RX_EMPTY};
use crate::sockets::{Kind, LocalAddr4, SocketKey, SOCKETS};

const OWED: Owed = Owed { ipc: 9, op: 7, request_id: 77 };

/// A loopback listener of `pid` on `port`, as BIND then LISTEN leave it.
pub(crate) fn listener(pid: u32, port: u16) -> SocketKey {
    let key = SOCKETS.open(pid, Kind::Stream).unwrap();
    SOCKETS.with(key, |s| {
        s.local = Some(LocalAddr4 { port });
        s.bound = true;
    });
    assert_eq!(listen(key), Ok(()));
    key
}

fn level(key: SocketKey) -> u8 {
    SOCKETS.with(key, |s| s.tunnel_level).unwrap()
}

pub(crate) fn read(key: SocketKey) -> Result<Vec<u8>, u16> {
    let mut out = [0u8; 256];
    recv(key, &mut out).map(|n| out[..n].to_vec())
}

#[test]
fn a_connect_pairs_with_the_listener_and_bytes_go_both_ways_unsent() {
    let _t = fresh();
    let (_s, _) = (serial(), (take_sent(), take_replies()));
    let l = listener(200, 6000);
    let c = SOCKETS.open(201, Kind::Stream).unwrap();
    assert_eq!(connect(c, 6000), Ok(()));
    assert_eq!(level(l) & READABLE, READABLE, "a connection waits");
    assert_eq!(connect(c, 6000), Err(E_ALREADY_BOUND), "once paired");
    let s = accept(l).expect("accepted");
    assert_eq!(s.pid, 200, "the listener's process owns its end");
    assert_eq!(level(l), 0);
    assert_eq!(accept(l), Err(E_NO_TRANSPORT), "nothing more waits");
    assert_eq!(send(c, b"ping", OWED), Some(E_OK));
    assert_eq!(read(s), Ok(b"ping".to_vec()));
    assert_eq!(send(s, b"pong", OWED), Some(E_OK));
    assert_eq!(read(c), Ok(b"pong".to_vec()));
    assert_eq!(read(c), Err(E_RX_EMPTY), "nothing yet is not the end");
    assert!(take_sent().is_empty() && take_replies().is_empty(), "no service, no process");
}

#[test]
fn a_port_no_loopback_listener_holds_is_refused() {
    let _t = fresh();
    let _s = serial();
    let c = SOCKETS.open(202, Kind::Stream).unwrap();
    assert_eq!(connect(c, 6001), Err(E_CONN_REFUSED));
    let l = listener(203, 6001);
    close_listener(l);
    SOCKETS.close(l);
    assert_eq!(connect(c, 6001), Err(E_CONN_REFUSED), "its listener closed");
}

#[test]
fn a_close_or_a_shut_write_half_is_the_peers_end_of_stream() {
    let _t = fresh();
    let _s = serial();
    let l = listener(204, 6002);
    let c = SOCKETS.open(205, Kind::Stream).unwrap();
    connect(c, 6002).unwrap();
    let s = accept(l).unwrap();
    assert_eq!(send(c, b"last", OWED), Some(E_OK));
    finish(c);
    assert_eq!(read(s), Ok(b"last".to_vec()), "what was sent comes first");
    assert_eq!(read(s), Ok(Vec::new()), "then the end");
    assert_eq!(level(s) & FINISHED, FINISHED);
    assert_eq!(send(s, b"back", OWED), Some(E_OK), "the other half is still open");
    assert_eq!(read(c), Ok(b"back".to_vec()));
    close(s);
    assert_eq!(read(c), Ok(Vec::new()));
    assert_eq!(send(c, b"x", OWED), Some(E_NO_TRANSPORT), "its peer is gone");
    assert_eq!(level(c) & WRITABLE, 0);
}

#[test]
fn a_send_past_the_peers_room_waits_for_a_read() {
    let _t = fresh();
    let _s = serial();
    let _ = take_replies();
    let l = listener(206, 6003);
    let c = SOCKETS.open(207, Kind::Stream).unwrap();
    connect(c, 6003).unwrap();
    let s = accept(l).unwrap();
    assert_eq!(send(c, &vec![1u8; STREAM_IN_MAX], OWED), Some(E_OK));
    assert_eq!(level(c) & WRITABLE, 0, "no room");
    assert_eq!(send(c, b"more", OWED), None, "held");
    let mut big = vec![0u8; STREAM_IN_MAX];
    assert_eq!(recv(s, &mut big), Ok(STREAM_IN_MAX));
    let r = take_replies();
    assert_eq!(r.len(), 1, "the held send is answered once it fits");
    assert_eq!(r[0].bytes[12..16], 77u32.to_le_bytes(), "the call it answers");
    assert_eq!(read(s), Ok(b"more".to_vec()));
}
