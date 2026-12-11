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

//! The port of a stream socket is net.sockets' own to give, as loopback needs
//! one: bound to port 0 it gets one from the dynamic range that no bound
//! stream socket holds, and a port another socket still holds is refused
//! (EADDRINUSE to the library, which then tries another) until it is let go.

use std::collections::HashSet;

use nonos_libc::serial;

use crate::bind_tests::{bind_as, local};
use crate::fresh_table::fresh;
use crate::protocol::{E_NO_TRANSPORT, E_OK};
use crate::server::handlers::ephemeral::FIRST;
use crate::sockets::{Kind, SOCKETS};

#[test]
fn port_zero_gives_each_stream_its_own_dynamic_port() {
    let _t = fresh();
    let _s = serial();
    let mut seen = HashSet::new();
    for pid in [90, 90, 91, 92] {
        let key = SOCKETS.open(pid, Kind::Stream).unwrap();
        assert_eq!(bind_as(pid, key.handle, 0), E_OK);
        let port = local(key).expect("bound");
        assert!(port >= FIRST, "{port} is in the dynamic range");
        assert!(seen.insert(port), "{port} handed out twice while held");
    }
}

#[test]
fn a_port_still_held_is_refused_and_free_again_once_let_go() {
    let _t = fresh();
    let _s = serial();
    let first = SOCKETS.open(93, Kind::Stream).unwrap();
    assert_eq!(bind_as(93, first.handle, 8080), E_OK);
    let other = SOCKETS.open(94, Kind::Stream).unwrap();
    assert_eq!(bind_as(94, other.handle, 8080), E_NO_TRANSPORT, "another process");
    let same = SOCKETS.open(93, Kind::Stream).unwrap();
    assert_eq!(bind_as(93, same.handle, 8080), E_NO_TRANSPORT, "the same process");
    assert!(SOCKETS.close(first));
    assert_eq!(bind_as(94, other.handle, 8080), E_OK, "free once the holder closed");
    assert_eq!(local(other), Some(8080));
}

#[test]
fn a_datagram_port_does_not_hold_a_stream_port() {
    let _t = fresh();
    let _s = serial();
    nonos_libc::set_responder(|_, req| {
        let mut r = vec![0u8; 20];
        r[..8].copy_from_slice(&req[..8]);
        r
    });
    let udp = SOCKETS.open(95, Kind::Datagram).unwrap();
    assert_eq!(bind_as(95, udp.handle, 7000), E_OK);
    let tcp = SOCKETS.open(95, Kind::Stream).unwrap();
    assert_eq!(bind_as(95, tcp.handle, 7000), E_OK, "each family has its own ports");
}
