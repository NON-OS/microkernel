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

//! Loopback datagram queues at their edges (capsule_net_sockets
//! loopback/dgram.rs): only a bound datagram socket on the very port takes
//! one, they are read in the order sent and cut to the reader's room, a
//! read frees the bytes it held, and forgetting a socket keeps the others.

use nonos_libc::serial;

use crate::fresh_table::fresh;
use crate::loopback::dgram::{deliver, forget, take, waiting};
use crate::loopback::rules::DGRAM_BYTES;
use crate::sockets::{Kind, LocalAddr4, SocketKey, SOCKETS};

fn at(pid: u32, kind: Kind, port: u16, bound: bool) -> SocketKey {
    let key = SOCKETS.open(pid, kind).unwrap();
    SOCKETS.with(key, |s| {
        s.local = Some(LocalAddr4 { port });
        s.bound = bound;
    });
    key
}

#[test]
fn only_a_bound_datagram_socket_on_the_very_port_takes_one() {
    let _t = fresh();
    let _s = serial();
    at(110, Kind::Stream, 40010, true);
    assert!(!deliver(110, 1, 40010, b"x"), "a bound stream");
    at(110, Kind::Datagram, 40011, false);
    assert!(!deliver(110, 1, 40011, b"x"), "a datagram socket not bound");
    at(110, Kind::Datagram, 40012, true);
    assert!(!deliver(110, 1, 40013, b"x"), "the next port");
}

#[test]
fn datagrams_are_read_in_order_cut_to_the_room_and_free_their_bytes() {
    let _t = fresh();
    let _s = serial();
    let to = at(111, Kind::Datagram, 40014, true);
    assert!(deliver(111, 7, 40014, b"first") && deliver(111, 7, 40014, b"second"));
    let mut small = [0u8; 8];
    assert_eq!(take(to, &mut small), Some(8), "cut to the room");
    assert_eq!(&small[6..], b"fi");
    let mut out = [0u8; 32];
    assert_eq!(take(to, &mut out), Some(12));
    assert_eq!(&out[6..12], b"second");
    let big = vec![0u8; DGRAM_BYTES / 4];
    assert!((0..4).all(|_| deliver(111, 7, 40014, &big)));
    assert!(take(to, &mut out).is_some());
    assert!(deliver(111, 7, 40014, &big), "a read frees the bytes it held");
}

#[test]
fn forgetting_a_socket_keeps_the_others() {
    let _t = fresh();
    let _s = serial();
    let a = at(112, Kind::Datagram, 40015, true);
    let b = at(112, Kind::Datagram, 40016, true);
    assert!(deliver(112, 1, 40015, b"a") && deliver(112, 1, 40016, b"b"));
    forget(a);
    assert!(!waiting(a));
    assert!(waiting(b), "its queue is its own");
}
