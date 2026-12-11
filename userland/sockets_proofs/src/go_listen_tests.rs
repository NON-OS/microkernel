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

//! `net.Listen("tcp", "127.0.0.1:0")` from the Go port, as net.sockets'
//! LISTEN handler takes it (handlers/listen.rs): a stream socket bound at a
//! dynamic port, the port Go picks or port 0, of a capsule that is not
//! nsh.front, becomes a loopback listener a connect reaches. Its refusals
//! are LISTEN, never NO_TRANSPORT (status 6), which the port read as
//! EACCES; before loopback listeners every such LISTEN was answered 6.

use nonos_libc::serial;

use crate::bind_tests::{bind_as, local};
use crate::fresh_table::fresh;
use crate::loopback::listen::{connect, listen};
use crate::loopback::rules::LISTENERS_PER_PROCESS;
use crate::protocol::{E_ALREADY_BOUND, E_NO_TRANSPORT, E_OK, E_TABLE_FULL};
use crate::server::handlers::listen_who::listener_allowed;
use crate::server::handlers::passive::listen_port;
use crate::sockets::{Kind, SocketKey, SOCKETS};

const GO: u32 = 300;

/// The steps of LISTEN for a capsule that is not nsh.front: the port, then the
/// loopback listener, as handlers/listen.rs makes them.
fn listen_as_go(key: SocketKey, front: Option<u32>) -> Result<u16, u16> {
    let sock = SOCKETS.with(key, |s| *s).ok_or(E_NO_TRANSPORT)?;
    let port = listen_port(&sock)?;
    assert!(!listener_allowed(key.pid, front), "not the front end");
    listen(key).map(|()| port)
}

#[test]
fn a_listen_at_port_zero_or_a_picked_port_is_a_loopback_listener() {
    let _t = fresh();
    let _s = serial();
    for (port, front) in [(0, None), (49_200, None), (0, Some(7))] {
        let key = SOCKETS.open(GO, Kind::Stream).unwrap();
        assert_eq!(bind_as(GO, key.handle, port), E_OK);
        let bound = local(key).expect("bound");
        assert_eq!(listen_as_go(key, front), Ok(bound));
        let client = SOCKETS.open(GO, Kind::Stream).unwrap();
        assert_eq!(connect(client, bound), Ok(()), "a connect to it pairs");
    }
}

#[test]
fn a_go_listen_is_refused_by_its_own_bounds_never_with_status_6() {
    let _t = fresh();
    let _s = serial();
    let mut last = None;
    for _ in 0..=LISTENERS_PER_PROCESS {
        let key = SOCKETS.open(GO + 1, Kind::Stream).unwrap();
        assert_eq!(bind_as(GO + 1, key.handle, 0), E_OK);
        last = Some((key, listen_as_go(key, None)));
    }
    let (key, refused) = last.unwrap();
    assert_eq!(refused, Err(E_TABLE_FULL), "past the listeners a process holds");
    SOCKETS.close(key);
    let again = SOCKETS.first(|s| s.key.pid == GO + 1 && s.listening).unwrap();
    assert_eq!(listen_as_go(again.key, None), Err(E_ALREADY_BOUND), "a second LISTEN");
}
