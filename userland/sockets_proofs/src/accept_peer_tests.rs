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

//! NKA-2026-143: an ACCEPT answer of net.sockets names the peer after the
//! new handle (protocol/accept_body.rs), from what net.core names or from
//! the loopback pair, and an older answer of four bytes reads as no peer.

use crate::fresh_table::fresh;
use crate::loopback::listen::{accept, connect};
use crate::loopback_stream_tests::listener;
use crate::protocol::{accept_body, read_accept};
use crate::sockets::{Kind, LocalAddr4, SOCKETS};

const ACCEPT: &str = include_str!("../../capsule_net_sockets/src/server/handlers/accept.rs");
const TCP: &str = include_str!("../../capsule_net_sockets/src/clients/tcp.rs");

#[test]
fn the_answer_is_the_handle_then_the_peer_and_reads_back() {
    let body = accept_body(7, [10, 0, 2, 2], 40_000);
    assert_eq!(body[..4], 7u32.to_le_bytes());
    assert_eq!(read_accept(&body), Some((7, Some(([10, 0, 2, 2], 40_000)))));
    assert_eq!(read_accept(&body[..4]), Some((7, None)), "a handle alone is no peer");
    assert_eq!(read_accept(&body[..3]), None, "shorter than a handle");
}

#[test]
fn a_loopback_accept_knows_its_peer_port() {
    let _t = fresh();
    let l = listener(300, 6100);
    let c = SOCKETS.open(301, Kind::Stream).unwrap();
    SOCKETS.with(c, |s| s.local = Some(LocalAddr4 { port: 51_000 }));
    assert_eq!(connect(c, 6100), Ok(()));
    let got = accept(l).expect("the pair is handed over");
    let peer = SOCKETS.with(got, |s| s.remote).flatten().expect("a peer");
    assert_eq!((peer.ip, peer.port), ([127, 0, 0, 1], 51_000));
}

#[test]
fn the_handler_keeps_and_answers_the_peer() {
    let s: String = ACCEPT.split_whitespace().collect();
    assert!(s.contains("s.remote=remote;"), "the peer of net.core is not kept");
    assert!(s.contains("tx[20..30].copy_from_slice(&accept_body(key.handle,ip,port));"));
    assert!(
        s.contains("respond(pid,OP_ACCEPT,E_OK,req.request_id,10,tx);"),
        "the answer is the handle alone"
    );
    assert!(s.contains("Ok(key)=>answer(pid,req,key,tx),"), "the loopback answer names no peer");
    let t: String = TCP.split_whitespace().collect();
    assert!(
        t.contains("crate::protocol::read_accept(&out[..n.min(out.len())])"),
        "the peer is not read"
    );
}
