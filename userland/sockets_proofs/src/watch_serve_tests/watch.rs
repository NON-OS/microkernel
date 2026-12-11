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

//! The WATCH of a client: a rise net.core reports rings the waiter, and a doorbell
//! from anyone else, a waiter in another process, a socket not held or a
//! transport that cannot be watched is refused.

use nonos_libc::{end_pid, set_group};

use super::world::world;
use super::{doorbell, rung, stream, watch_body, APP, CORE, NTCP, NUDP, WAITER};
use crate::protocol::{E_BAD_KIND, E_BAD_LEN, E_BAD_WAITER, E_NOT_BOUND, E_NO_HANDLE};
use crate::sockets::{Kind, LocalAddr4, SOCKETS};
use crate::watch::fan::token_of;
use crate::watch::serve;
use crate::watch::table::{Ready, HUP, READ, WRITE};

#[test]
fn a_watch_rings_its_waiter_when_net_core_says_the_socket_rose() {
    let w = world();
    let key = stream(APP, 7);
    assert_eq!(serve::watch(APP, &watch_body(key.handle, READ, 99, WAITER)), Ok(0));
    {
        let seen = w.core.seen.lock().unwrap();
        let (magic, op, body) = seen.last().unwrap();
        assert_eq!((*magic, *op), (NTCP, 11), "net.core's WATCH, on the transport");
        assert_eq!(&body[0..4], &7u32.to_le_bytes());
        assert_eq!(&body[8..16], &token_of(key).to_le_bytes(), "the socket's key as token");
    }
    let bell = doorbell(5, &[Ready { token: token_of(key), bits: READ }]);
    assert!(serve::from_core(CORE, &bell));
    let seen = w.core.seen.lock().unwrap().clone();
    assert_eq!(
        seen.last().map(|(m, o, b)| (*m, *o, b.clone())),
        Some((NTCP, 13, 5u64.to_le_bytes().to_vec()))
    );
    let r = rung();
    assert_eq!(r.len(), 1);
    assert_eq!((r[0].0, r[0].2.clone()), (WAITER, vec![Ready { token: 99, bits: READ }]));
    assert!(!serve::owed());
}

#[test]
fn a_doorbell_from_anyone_but_net_core_is_not_taken() {
    let _w = world();
    let key = stream(APP, 7);
    serve::watch(APP, &watch_body(key.handle, READ, 99, WAITER)).unwrap();
    let bell = doorbell(5, &[Ready { token: token_of(key), bits: READ }]);
    assert!(!serve::from_core(APP, &bell));
    assert!(!serve::from_core(0, &bell));
    assert!(rung().is_empty());
}

#[test]
fn a_waiter_outside_the_callers_process_is_refused() {
    let w = world();
    let key = stream(APP, 7);
    set_group(77, 77);
    assert_eq!(serve::watch(APP, &watch_body(key.handle, READ, 1, 77)), Err(E_BAD_WAITER));
    end_pid(78);
    assert_eq!(serve::watch(APP, &watch_body(key.handle, READ, 1, 78)), Err(E_BAD_WAITER));
    assert!(w.core.seen.lock().unwrap().is_empty(), "nothing asked of net.core");
}

#[test]
fn a_watch_names_a_held_socket_a_valid_interest_and_a_transport_that_can_be_watched() {
    let _w = world();
    let key = stream(APP, 7);
    assert_eq!(serve::watch(APP, &watch_body(key.handle + 1, READ, 1, WAITER)), Err(E_NO_HANDLE));
    assert_eq!(serve::watch(WAITER, &watch_body(key.handle, READ, 1, WAITER)), Err(E_NO_HANDLE));
    assert_eq!(serve::watch(APP, &watch_body(key.handle, 0, 1, WAITER)), Err(E_BAD_LEN));
    assert_eq!(serve::watch(APP, &watch_body(key.handle, HUP, 1, WAITER)), Err(E_BAD_LEN));
    assert_eq!(serve::watch(APP, &watch_body(key.handle, READ, 1, WAITER)[..19]), Err(E_BAD_LEN));
    let dgram = SOCKETS.open(APP, Kind::Datagram).unwrap();
    assert_eq!(serve::watch(APP, &watch_body(dgram.handle, READ, 1, WAITER)), Err(E_NOT_BOUND));
    let mix = SOCKETS.open(APP, Kind::Mixnet).unwrap();
    assert_eq!(serve::watch(APP, &watch_body(mix.handle, READ, 1, WAITER)), Err(E_BAD_KIND));
}

#[test]
fn a_bound_datagram_socket_is_watched_by_its_port() {
    let w = world();
    let key = SOCKETS.open(APP, Kind::Datagram).unwrap();
    SOCKETS.with(key, |s| s.local = Some(LocalAddr4 { port: 5353 })).unwrap();
    *w.core.level.lock().unwrap() = WRITE;
    assert_eq!(serve::watch(APP, &watch_body(key.handle, READ | WRITE, 3, WAITER)), Ok(WRITE));
    let seen = w.core.seen.lock().unwrap();
    let (magic, op, body) = seen.last().unwrap();
    assert_eq!((*magic, *op, &body[0..2]), (NUDP, 7, &5353u16.to_le_bytes()[..]));
}
