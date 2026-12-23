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

//! Endpoint IPC over the tables of the core (src/capabilities/core/ipc): the
//! four meetings of send and receive, a call one-shot reply, first come
//! first served, and refusals that change nothing.

use super::core_rule::ipc::{
    receive, reply, send, IpcError, Received, Sent, TState, RIGHT_RECV, RIGHT_SEND,
};
use super::core_rule::{Cap, KIND_ENDPOINT};
use super::ipc_world::*;

#[test]
fn a_send_with_no_receiver_blocks_and_the_receive_takes_it() {
    let (t, mut ipc) = world(2);
    let mut clock = 1;
    assert_eq!(send(&t, &mut ipc, &mut clock, 0, 1, msg(5), false), Ok(Sent::Blocked));
    assert_eq!(receive(&t, &mut ipc, &mut clock, 1, 1, 0), Ok(Received::Took { from: 0 }));
    assert_eq!(ipc.inbox[1].unwrap().msg.words[0], 5);
    assert_eq!((ipc.th[0], ipc.th[1]), (TState::Running, TState::Running));
    assert_eq!(clock, 3);
}

#[test]
fn a_waiting_receiver_is_handed_the_send() {
    let (t, mut ipc) = world(2);
    let mut clock = 1;
    assert_eq!(receive(&t, &mut ipc, &mut clock, 1, 1, 0), Ok(Received::Blocked));
    assert_eq!(send(&t, &mut ipc, &mut clock, 0, 1, msg(9), false), Ok(Sent::Delivered { to: 1 }));
    assert_eq!(ipc.inbox[1].unwrap().msg.words[0], 9);
    assert_eq!(ipc.th[1], TState::Running);
}

#[test]
fn a_call_waits_for_its_one_reply_and_the_server_answers_before_receiving() {
    let (t, mut ipc) = world(2);
    let mut clock = 1;
    receive(&t, &mut ipc, &mut clock, 1, 1, 0).unwrap();
    send(&t, &mut ipc, &mut clock, 0, 1, msg(1), true).unwrap();
    assert_eq!(ipc.th[0], TState::ReplyWait { server: 1 });
    assert_eq!(receive(&t, &mut ipc, &mut clock, 1, 1, 0), Err(IpcError::OwesReply));
    assert_eq!(reply(&mut ipc, &mut clock, 1, msg(2)), Ok(0));
    let got = ipc.inbox[0].unwrap();
    assert_eq!((got.badge, got.msg.words[0], ipc.th[0]), (0, 2, TState::Running));
    assert_eq!(
        reply(&mut ipc, &mut clock, 1, msg(3)),
        Err(IpcError::NoRight),
        "the right is spent"
    );
}

#[test]
fn the_sender_that_blocked_first_is_taken_first() {
    let (t, mut ipc) = world(4);
    let mut clock = 1;
    for p in [2, 0, 3] {
        send(&t, &mut ipc, &mut clock, p, 1, msg(p as u64), false).unwrap();
    }
    for want in [2, 0, 3] {
        assert_eq!(receive(&t, &mut ipc, &mut clock, 1, 1, 0), Ok(Received::Took { from: want }));
    }
    assert_eq!(receive(&t, &mut ipc, &mut clock, 1, 1, 0), Ok(Received::Blocked));
}

#[test]
fn a_refused_call_changes_nothing() {
    let (mut t, mut ipc) = world(3);
    t[0].slots[2] = Some(Cap {
        object: EP,
        kind: KIND_ENDPOINT,
        class: 2,
        rights: RIGHT_RECV,
        badge: 0,
        parent: None,
        born: 0,
    });
    t[0].slots[3] = Some(Cap {
        object: 5,
        kind: 4,
        class: 2,
        rights: RIGHT_SEND,
        badge: 0,
        parent: None,
        born: 0,
    });
    let mut clock = 1;
    assert_eq!(send(&t, &mut ipc, &mut clock, 0, 2, msg(1), false), Err(IpcError::NoRight));
    assert_eq!(send(&t, &mut ipc, &mut clock, 0, 3, msg(1), false), Err(IpcError::NotEndpoint));
    assert_eq!(send(&t, &mut ipc, &mut clock, 0, 4, msg(1), false), Err(IpcError::Empty));
    assert_eq!(send(&t, &mut ipc, &mut clock, 0, 8, msg(1), false), Err(IpcError::BadHandle));
    assert_eq!(send(&t, &mut ipc, &mut clock, 7, 1, msg(1), false), Err(IpcError::NoCaller));
    send(&t, &mut ipc, &mut clock, 2, 1, msg(1), false).unwrap();
    let before = (ipc.th.clone(), ipc.inbox.clone(), clock);
    assert_eq!(send(&t, &mut ipc, &mut clock, 2, 1, msg(1), false), Err(IpcError::NotRunning));
    assert_eq!((ipc.th.clone(), ipc.inbox.clone(), clock), before);
}
