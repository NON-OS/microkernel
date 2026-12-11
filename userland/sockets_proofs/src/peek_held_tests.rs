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

//! What PEEK holds: the front of a stream, read again and then read once; a
//! datagram whole, read once and cut as UDP cuts it; nothing kept past a
//! close; and a socket with bytes held answers POLL readable, not finished,
//! even when its transport cannot answer.

use nonos_libc::{serial, set_responder, take_replies};

use crate::fresh_table::fresh;
use crate::protocol::{E_OK, OP_POLL};
use crate::server::handlers::poll::handle;
use crate::server::handlers::{held, shut};
use crate::server::parse_req::Request;
use crate::sockets::{Kind, SocketKey, SOCKETS};

fn key(pid: u32, handle: u32) -> SocketKey {
    SocketKey { pid, handle }
}

#[test]
fn a_streams_held_bytes_are_looked_at_again_then_read_once_in_order() {
    let k = key(901, 1);
    held::add(k, b"hello ");
    held::add(k, b"world");
    let mut out = [0u8; 5];
    assert_eq!(held::look(k, &mut out), 5);
    assert_eq!(held::look(k, &mut out), 5, "a look takes nothing");
    assert_eq!(&out, b"hello");
    assert_eq!(held::take(k, &mut out, false), Some(5));
    assert_eq!(&out, b"hello");
    let mut rest = [0u8; 16];
    assert_eq!(held::take(k, &mut rest, false), Some(6));
    assert_eq!(&rest[..6], b" world");
    assert_eq!(held::take(k, &mut rest, false), None, "then the transport is read");
}

#[test]
fn a_datagram_is_read_whole_or_cut_and_never_split() {
    let k = key(902, 1);
    held::add(k, b"\x0a\x00\x00\x01\x35\x00payload");
    let mut out = [0u8; 8];
    assert_eq!(held::take(k, &mut out, true), Some(8));
    assert_eq!(held::len(k), 0, "what did not fit is gone");
}

#[test]
fn a_closed_socket_keeps_nothing_for_the_next_one_on_its_handle() {
    let k = key(903, 4);
    held::add(k, b"secret");
    held::release(k);
    assert_eq!(held::len(k), 0);
    assert_eq!(held::len(key(904, 4)), 0, "another process's handle 4 never held it");
}

fn poll_as(pid: u32, socket: u32) -> (u16, Option<u8>) {
    let _ = take_replies();
    let mut tx = [0u8; 64];
    handle(pid, &Request { op: OP_POLL, request_id: 9 }, &socket.to_le_bytes(), &mut tx);
    let r = take_replies();
    let b = &r[0].bytes;
    let len = u32::from_le_bytes([b[16], b[17], b[18], b[19]]);
    (u16::from_le_bytes([b[8], b[9]]), (len == 1).then(|| b[20]))
}

/// The transport says finished, writable and nothing to read, or cannot
/// answer at all: with bytes held the socket is readable and not finished.
#[test]
fn held_bytes_are_readable_whatever_the_transport_answers() {
    let _t = fresh();
    let _s = serial();
    let s = SOCKETS.open(905, Kind::Stream).expect("a socket");
    SOCKETS.with(s, |x| x.transport_handle = 7).expect("held");
    held::add(s, b"x");
    for (errno, bits, want) in [(0u16, 0x06u8, 0x03u8), (3, 0, 0x01)] {
        set_responder(move |_endpoint, req| {
            let mut r = vec![0u8; 21];
            r[0..8].copy_from_slice(&req[0..8]);
            r[8..10].copy_from_slice(&errno.to_le_bytes());
            r[16..20].copy_from_slice(&1u32.to_le_bytes());
            r[20] = bits;
            r
        });
        assert_eq!(poll_as(905, s.handle), (E_OK, Some(want)));
    }
    held::release(s);
}

#[test]
fn shutdown_names_its_halves_as_shutdown_numbers_them() {
    assert_eq!(shut::halves_of(0), Some(shut::READ));
    assert_eq!(shut::halves_of(1), Some(shut::WRITE));
    assert_eq!(shut::halves_of(2), Some(shut::READ | shut::WRITE));
    assert_eq!(shut::halves_of(3), None);
}

#[test]
fn a_shut_half_stays_shut_until_the_socket_closes() {
    let k = key(906, 2);
    shut::shut(k, shut::WRITE);
    shut::shut(k, shut::READ);
    shut::shut(k, shut::WRITE);
    assert_eq!(shut::halves(k), shut::READ | shut::WRITE);
    assert_eq!(shut::halves(key(907, 2)), 0, "another process's handle 2 is whole");
    shut::release(k);
    assert_eq!(shut::halves(k), 0);
}

/// A shut read half is readable and finished at once, and net.core is not
/// asked: the end is this service to say.
#[test]
fn a_shut_read_half_polls_as_the_end_without_asking_the_transport() {
    let _t = fresh();
    let _s = serial();
    let s = SOCKETS.open(908, Kind::Stream).expect("a socket");
    SOCKETS.with(s, |x| x.transport_handle = 9).expect("held");
    set_responder(|_endpoint, _req| panic!("the transport was asked"));
    shut::shut(s, shut::READ);
    assert_eq!(poll_as(908, s.handle), (E_OK, Some(0x05)));
    shut::release(s);
}
