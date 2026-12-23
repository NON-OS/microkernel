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

//! Loopback listeners (capsule_net_sockets loopback/listen.rs): a socket
//! already in use connects nowhere, only a loopback listener is reached or
//! counted, a stream end at either process cap refuses, each end knows
//! both ports, and a closed listener leaves nothing to accept.

use nonos_libc::serial;

use crate::fresh_table::fresh;
use crate::loopback::listen::{accept, close_listener, connect, listen};
use crate::loopback::rules::{LISTENERS_PER_PROCESS, STREAMS_PER_PROCESS};
use crate::loopback::stream::pair;
use crate::loopback_stream_tests::listener;
use crate::protocol::{E_ALREADY_BOUND, E_CONN_REFUSED, E_NO_TRANSPORT, E_TABLE_FULL};
use crate::sockets::{Kind, LocalAddr4, SocketKey, SOCKETS};

/// A stream socket of `pid` listening on `port` through net.tcp, not loopback.
fn tcp_listener(pid: u32, port: u16) -> SocketKey {
    let key = SOCKETS.open(pid, Kind::Stream).unwrap();
    SOCKETS.with(key, |s| {
        s.local = Some(LocalAddr4 { port });
        s.listening = true;
    });
    key
}

/// `pid` holding `n` loopback stream ends, paired among themselves.
fn hold_ends(pid: u32, n: usize) {
    for i in 0..n as u32 / 2 {
        let at = |h| SocketKey { pid, handle: 0x7000_0000 + 2 * i + h };
        pair(at(0), at(1));
    }
}

#[test]
fn a_socket_already_in_use_connects_nowhere() {
    let _t = fresh();
    let _s = serial();
    listener(220, 6020);
    let busy: [fn(&mut crate::sockets::Socket); 3] =
        [|s| s.listening = true, |s| s.tunnel = true, |s| s.transport_handle = 5];
    for mark in busy {
        let c = SOCKETS.open(221, Kind::Stream).unwrap();
        SOCKETS.with(c, mark);
        assert_eq!(connect(c, 6020), Err(E_ALREADY_BOUND));
    }
    let unknown = SocketKey { pid: 221, handle: 0x6fff_ffff };
    assert_eq!(connect(unknown, 6020), Err(E_ALREADY_BOUND), "no such socket");
}

#[test]
fn only_a_loopback_listener_is_reached_or_counted() {
    let _t = fresh();
    let _s = serial();
    for port in 0..LISTENERS_PER_PROCESS as u16 {
        tcp_listener(222, 6030 + port);
    }
    let c = SOCKETS.open(223, Kind::Stream).unwrap();
    assert_eq!(connect(c, 6030), Err(E_CONN_REFUSED), "a net.tcp listener");
    let own = SOCKETS.open(222, Kind::Stream).unwrap();
    SOCKETS.with(own, |s| s.local = Some(LocalAddr4 { port: 6040 }));
    assert_eq!(listen(own), Ok(()), "net.tcp listeners take no loopback share");
}

#[test]
fn a_stream_end_at_either_process_cap_refuses() {
    let _t = fresh();
    let _s = serial();
    listener(224, 6050);
    hold_ends(224, STREAMS_PER_PROCESS);
    let c = SOCKETS.open(225, Kind::Stream).unwrap();
    assert_eq!(connect(c, 6050), Err(E_TABLE_FULL), "the listener's process");
    listener(226, 6051);
    for _ in 0..2 {
        let c = SOCKETS.open(227, Kind::Stream).unwrap();
        assert_eq!(connect(c, 6051), Ok(()), "short of the cap");
    }
    hold_ends(227, STREAMS_PER_PROCESS - 2);
    let c = SOCKETS.open(227, Kind::Stream).unwrap();
    assert_eq!(connect(c, 6051), Err(E_TABLE_FULL), "the client's process");
}

#[test]
fn each_end_knows_both_ports_and_a_closed_listener_leaves_nothing() {
    let _t = fresh();
    let _s = serial();
    let l = listener(228, 6060);
    let c = SOCKETS.open(229, Kind::Stream).unwrap();
    SOCKETS.with(c, |s| s.local = Some(LocalAddr4 { port: 41000 }));
    connect(c, 6060).unwrap();
    let remote = SOCKETS.with(c, |s| s.remote.map(|r| r.port)).flatten();
    assert_eq!(remote, Some(6060), "the client reached the listener's port");
    let s = SOCKETS.first(|s| s.key.pid == 228 && s.key != l).unwrap();
    assert_eq!(s.local.map(|a| a.port), Some(6060), "the server end is at it");
    assert_eq!(s.remote.map(|r| r.port), Some(41000));
    close_listener(l);
    assert_eq!(accept(l), Err(E_NO_TRANSPORT), "nothing left to accept");
}
