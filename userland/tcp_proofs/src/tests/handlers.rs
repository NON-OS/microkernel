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

//! net.tcp's request handlers on entries set up by hand: LISTEN refuses
//! port 0 and a port already listened on and answers with its handle;
//! ACCEPT hands over the oldest waiting connection of the caller's own
//! listener; SEND refuses more than a segment, another's connection, one
//! not established and a full queue; CLOSE drops what is not open and
//! reaches only the caller's own.

use crate::peer::{fresh, handle_body, request, APP, LOCAL, REMOTE};
use crate::protocol::{
    E_BAD_ADDR, E_BAD_LEN, E_CLOSED, E_NO_SOCKET, E_OK, E_PORT_IN_USE, E_RX_EMPTY, E_TIMEOUT,
    OP_ACCEPT, OP_CLOSE, OP_LISTEN, OP_SEND,
};
use crate::state::TABLE;
use crate::tcp::{Endpoint4, State, Tcb, MSS, SND_BUF_MAX};

fn add(owner: u32, state: State) -> u32 {
    let mut tcb = Tcb::listen(Endpoint4 { ip: LOCAL, port: 81 });
    tcb.state = state;
    tcb.remote = Endpoint4 { ip: REMOTE, port: 40000 };
    TABLE.lock().insert(owner, 0, tcb).ok().expect("room")
}

fn held(h: u32) -> bool {
    TABLE.lock().by_handle_mut(h).is_some()
}

#[test]
fn listen_refuses_port_zero_and_a_port_taken_and_names_its_handle() {
    let _g = fresh();
    assert_eq!(request(OP_LISTEN, &0u16.to_le_bytes()).0, E_BAD_ADDR);
    let (errno, body) = request(OP_LISTEN, &8080u16.to_le_bytes());
    assert_eq!(errno, E_OK);
    let h = u32::from_le_bytes([body[0], body[1], body[2], body[3]]);
    assert!(TABLE.lock().owned_mut(APP, h).is_some_and(|e| e.tcb.state == State::Listen));
    assert_eq!(request(OP_LISTEN, &8080u16.to_le_bytes()).0, E_PORT_IN_USE);
}

#[test]
fn accept_hands_over_the_oldest_of_the_callers_own_listener() {
    let _g = fresh();
    let theirs = add(APP + 50, State::Listen);
    let mine = add(APP, State::Listen);
    for (l, child) in [(theirs, 4), (mine, 5), (mine, 6)] {
        if let Some(e) = TABLE.lock().by_handle_mut(l) {
            assert!(e.push_accept(child));
        }
    }
    assert_eq!(request(OP_ACCEPT, &handle_body(theirs)).0, E_RX_EMPTY, "not the caller's");
    assert_eq!(request(OP_ACCEPT, &handle_body(mine)), (E_OK, 5u32.to_le_bytes().to_vec()));
}

#[test]
fn send_refuses_a_long_body_another_s_a_closed_one_and_a_full_queue() {
    let _g = fresh();
    let body = |h: u32, n: usize| [handle_body(h), vec![1; n]].concat();
    let mine = add(APP, State::Established);
    assert_eq!(request(OP_SEND, &body(mine, MSS + 1)).0, E_BAD_LEN);
    let theirs = add(APP + 50, State::Established);
    assert_eq!(request(OP_SEND, &body(theirs, 1)).0, E_NO_SOCKET);
    let listening = add(APP, State::Listen);
    assert_eq!(request(OP_SEND, &body(listening, 1)).0, E_CLOSED);
    if let Some(e) = TABLE.lock().by_handle_mut(mine) {
        e.snd_buf.extend(vec![0; SND_BUF_MAX]);
    }
    assert_eq!(request(OP_SEND, &body(mine, 1)).0, E_TIMEOUT);
}

#[test]
fn close_drops_what_is_not_open_and_reaches_only_the_callers_own() {
    let _g = fresh();
    let mine = add(APP, State::SynSent);
    let theirs = add(APP + 50, State::SynSent);
    assert_eq!(request(OP_CLOSE, &handle_body(theirs)).0, E_NO_SOCKET);
    assert!(held(theirs));
    assert_eq!(request(OP_CLOSE, &handle_body(mine)).0, E_OK);
    assert!(!held(mine));
}
