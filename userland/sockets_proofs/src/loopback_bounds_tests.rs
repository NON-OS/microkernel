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

//! Loopback bounds and where it sits in the handlers: a backlog, a
//! process listeners and its streams are each capped, so no capsule fills
//! net.sockets; a listener closing ends what waits on it; a stream to
//! 127/8 is loopback whatever the network; and the handlers turn to
//! loopback before any transport.

use nonos_libc::serial;

use crate::fresh_table::fresh;
use crate::loopback::listen::{accept, close_listener, connect, listen};
use crate::loopback::rules::{BACKLOG_MAX, LISTENERS_PER_PROCESS, STREAMS_PER_PROCESS};
use crate::loopback_stream_tests::{listener, read};
use crate::protocol::{E_CONN_REFUSED, E_TABLE_FULL};
use crate::server::handlers::addr_route::{addr_route, Way};
use crate::sockets::{Kind, LocalAddr4, SOCKETS};

const LISTEN: &str = include_str!("../../capsule_net_sockets/src/server/handlers/listen.rs");
const CONNECT: &str =
    include_str!("../../capsule_net_sockets/src/server/handlers/connect/handle.rs");
const CONNECT_NB: &str =
    include_str!("../../capsule_net_sockets/src/server/handlers/connect/handle_nb.rs");

#[test]
fn the_backlog_listeners_and_streams_are_bounded() {
    let _t = fresh();
    let _s = serial();
    let l = listener(208, 6004);
    for _ in 0..BACKLOG_MAX {
        connect(SOCKETS.open(209, Kind::Stream).unwrap(), 6004).unwrap();
    }
    let late = SOCKETS.open(209, Kind::Stream).unwrap();
    assert_eq!(connect(late, 6004), Err(E_CONN_REFUSED), "a full backlog");
    accept(l).unwrap();
    assert_eq!(connect(late, 6004), Ok(()), "room once one is accepted");
    for port in 1..LISTENERS_PER_PROCESS as u16 {
        listener(208, 6100 + port);
    }
    let one_more = SOCKETS.open(208, Kind::Stream).unwrap();
    SOCKETS.with(one_more, |s| s.local = Some(LocalAddr4 { port: 6200 }));
    assert_eq!(listen(one_more), Err(E_TABLE_FULL), "listeners per process");
    let mut made = 2 * (BACKLOG_MAX + 1);
    let refused = loop {
        let c = SOCKETS.open(210, Kind::Stream).unwrap();
        let port = 6101 + (made % (LISTENERS_PER_PROCESS - 1)) as u16;
        match connect(c, port) {
            Ok(()) => made += 2,
            Err(e) => break e,
        }
        while (1..LISTENERS_PER_PROCESS as u16).any(|p| {
            SOCKETS
                .first(|s| s.listening && s.local.is_some_and(|l| l.port == 6100 + p))
                .is_some_and(|s| accept(s.key).is_ok())
        }) {}
    };
    assert_eq!(refused, E_TABLE_FULL, "streams per process");
    assert!(made <= 2 * STREAMS_PER_PROCESS + 2 * (BACKLOG_MAX + 1));
}

#[test]
fn a_listener_closing_ends_what_waits_on_it() {
    let _t = fresh();
    let _s = serial();
    let l = listener(211, 6005);
    let c = SOCKETS.open(212, Kind::Stream).unwrap();
    connect(c, 6005).unwrap();
    let waiting = SOCKETS.count(|s| s.key.pid == 211);
    close_listener(l);
    assert_eq!(SOCKETS.count(|s| s.key.pid == 211), waiting - 1, "its end is gone");
    assert_eq!(read(c), Ok(Vec::new()), "the client reads the end");
}

#[test]
fn a_stream_to_loopback_is_never_routed_and_the_handlers_turn_to_it_first() {
    for direct in [true, false] {
        let way = addr_route(false, true, Some([127, 0, 0, 1]), || panic!("asked {direct}"));
        assert_eq!(way, Way::Loopback);
    }
    assert_eq!(addr_route(true, true, Some([127, 0, 0, 1]), || true), Way::Direct, "mixnet");
    let at = |src: &str, s: &str| src.find(s).unwrap_or_else(|| panic!("{s} is gone"));
    assert!(at(LISTEN, "crate::loopback::listen::listen(key)") < at(LISTEN, "tcp::listen("));
    assert!(at(CONNECT, "loop_connect(") < at(CONNECT, "update_stream::update_stream("));
    assert!(at(CONNECT_NB, "loop_connect(") < at(CONNECT_NB, "update_stream_nb("));
}
