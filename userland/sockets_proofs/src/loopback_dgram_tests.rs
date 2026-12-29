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

//! Loopback datagrams (capsule_net_sockets loopback/dgram.rs): one sent to
//! 127.0.0.0/8 reaches the socket bound to its port as RECV answers it,
//! with no call to any other service; none bound, or a full queue, drops
//! it; and the route never sends one anywhere else.

use std::sync::{Arc, Mutex};

use nonos_libc::{serial, set_responder, take_sent};

use crate::fresh_table::fresh;
use crate::loopback::dgram::{deliver, forget, take, waiting};
use crate::loopback::rules::{DGRAM_BYTES, DGRAM_QUEUE};
use crate::server::handlers::addr_route::{addr_route, Way};
use crate::sockets::{Kind, LocalAddr4, SocketKey, SOCKETS};

const SEND: &str = include_str!("../../capsule_net_sockets/src/server/handlers/send.rs");

/// A datagram socket of `pid` bound to `port`, as BIND leaves it.
fn bound(pid: u32, port: u16) -> SocketKey {
    let key = SOCKETS.open(pid, Kind::Datagram).unwrap();
    SOCKETS.with(key, |s| {
        s.local = Some(LocalAddr4 { port });
        s.bound = true;
    });
    key
}

/// Every call made to another service, kept.
fn calls() -> Arc<Mutex<Vec<Vec<u8>>>> {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let keep = Arc::clone(&seen);
    set_responder(move |_, req| {
        keep.lock().unwrap().push(req.to_vec());
        Vec::new()
    });
    seen
}

#[test]
fn a_datagram_reaches_the_socket_bound_to_its_port_and_nothing_else_is_called() {
    let _t = fresh();
    let _s = serial();
    let seen = calls();
    let _ = take_sent();
    let to = bound(100, 40000);
    assert!(deliver(100, 50000, 40000, b"x"));
    assert!(waiting(to));
    let mut out = [0u8; 64];
    assert_eq!(take(to, &mut out), Some(7));
    assert_eq!(&out[..7], &[127, 0, 0, 1, 0x50, 0xc3, b'x'], "from 127.0.0.1:50000");
    assert!(!waiting(to));
    assert_eq!(take(to, &mut out), None);
    assert!(seen.lock().unwrap().is_empty(), "no service was asked");
    assert!(take_sent().is_empty(), "nothing was pushed to any process");
}

#[test]
fn a_datagram_no_socket_takes_is_dropped() {
    let _t = fresh();
    let _s = serial();
    let stream = SOCKETS.open(101, Kind::Stream).unwrap();
    SOCKETS.with(stream, |s| s.local = Some(LocalAddr4 { port: 40001 }));
    assert!(!deliver(101, 50000, 40001, b"x"), "a stream on the port is not a datagram socket");
    assert!(!deliver(101, 50000, 40002, b"x"), "nothing bound");
}

#[test]
fn a_full_queue_drops_and_a_read_makes_room() {
    let _t = fresh();
    let _s = serial();
    let to = bound(102, 40003);
    for _ in 0..DGRAM_QUEUE {
        assert!(deliver(102, 1, 40003, b"d"));
    }
    assert!(!deliver(102, 1, 40003, b"d"), "one past the count");
    let mut out = [0u8; 8];
    assert!(take(to, &mut out).is_some());
    assert!(deliver(102, 1, 40003, b"d"), "room again");
    forget(to);
    assert!(!waiting(to));
    let big = vec![0u8; DGRAM_BYTES / 4];
    assert!((0..4).all(|_| deliver(102, 1, 40003, &big)));
    assert!(!deliver(102, 1, 40003, b"d"), "one past the bytes");
}

#[test]
fn a_datagram_to_loopback_is_never_routed_whatever_the_network() {
    for direct in [true, false] {
        let way = addr_route(false, false, Some([127, 0, 0, 1]), || panic!("asked {direct}"));
        assert_eq!(way, Way::Loopback);
        assert_eq!(addr_route(false, false, Some([127, 9, 9, 9]), || direct), Way::Loopback);
    }
    // The send handler queues it before it could reach net.udp.
    let lo = SEND.find("crate::loopback::dgram::deliver(").expect("loopback arm");
    assert!(lo < SEND.find("udp::send(").expect("udp arm"));
}
