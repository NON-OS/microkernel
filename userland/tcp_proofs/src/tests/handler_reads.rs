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

//! RECV and STATE on entries set up by hand, and the body reads every
//! handler makes: RECV answers no more than a reply holds whatever is
//! asked, and neither reaches another's connection or one that is gone; a
//! body one byte short of an address, a port or a handle is refused.

use crate::peer::{fresh, handle_body, request, APP, LOCAL, REMOTE};
use crate::protocol::{
    E_BAD_LEN, E_NO_SOCKET, E_OK, IPC_PAYLOAD_MAX, OP_CONNECT, OP_LISTEN, OP_RECV, OP_STATE,
};
use crate::state::TABLE;
use crate::tcp::{Endpoint4, State, Tcb};

fn add(owner: u32, rx: Vec<u8>) -> u32 {
    let mut tcb = Tcb::listen(Endpoint4 { ip: LOCAL, port: 81 });
    tcb.state = State::Established;
    tcb.remote = Endpoint4 { ip: REMOTE, port: 40000 };
    let mut t = TABLE.lock();
    let h = t.insert(owner, 0, tcb).ok().expect("room");
    if let Some(e) = t.by_handle_mut(h) {
        e.rx.push_back(rx);
    }
    h
}

#[test]
fn recv_answers_no_more_than_a_reply_holds() {
    let _g = fresh();
    let h = add(APP, vec![7; IPC_PAYLOAD_MAX + 10]);
    let body = [handle_body(h), u32::MAX.to_le_bytes().to_vec()].concat();
    let (errno, got) = request(OP_RECV, &body);
    assert_eq!((errno, got.len()), (E_OK, IPC_PAYLOAD_MAX));
}

#[test]
fn recv_and_state_reach_neither_anothers_connection_nor_one_gone() {
    let _g = fresh();
    let theirs = add(APP + 50, b"theirs".to_vec());
    assert_eq!(request(OP_RECV, &handle_body(theirs)).0, E_NO_SOCKET);
    assert_eq!(request(OP_STATE, &handle_body(theirs)).0, E_NO_SOCKET);
    assert_eq!(request(OP_RECV, &handle_body(0x7FFF_0000)).0, E_NO_SOCKET, "gone");
}

#[test]
fn a_body_one_byte_short_is_refused() {
    let _g = fresh();
    assert_eq!(request(OP_LISTEN, &[0x50]).0, E_BAD_LEN, "a port");
    assert_eq!(request(OP_STATE, &[1, 0, 0]).0, E_BAD_LEN, "a handle");
    assert_eq!(request(OP_CONNECT, &REMOTE[..3]).0, E_BAD_LEN, "an address");
}
