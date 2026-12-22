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
//! A queue head blocked on another generation of the same index is never
//! met (ipc/meet.rs matches the whole endpoint id): the send or receive
//! that would have met it blocks instead, a capability sent to it lands
//! nowhere, and the stale head is untouched.

use super::core_rule::ipc::{
    receive, send, transfer, Ipc, IpcError, Msg, Received, Sent, TState, OBJ_INDEX_BITS,
    RIGHT_GRANT, RIGHT_RECV, RIGHT_SEND,
};
use super::core_rule::{Cap, Table, KIND_ENDPOINT};

const EP: u64 = 77;
/// The same queue index as EP, one generation on.
const OTHER: u64 = EP + (1 << OBJ_INDEX_BITS);

fn world(n: usize) -> (Vec<Table>, Ipc) {
    let mut t: Vec<Table> = (0..n).map(|_| Table::new(u64::MAX, 8)).collect();
    for x in t.iter_mut() {
        x.slots[1] = Some(Cap {
            object: EP,
            kind: KIND_ENDPOINT,
            class: 2,
            rights: RIGHT_SEND | RIGHT_RECV,
            badge: 0,
            parent: None,
            born: 0,
        });
    }
    (t, Ipc::new(n, 128))
}

#[test]
fn a_receiver_blocked_on_another_generation_is_not_handed_a_send() {
    let (t, mut ipc) = world(2);
    let mut clock = 1;
    assert_eq!(receive(&t, &mut ipc, &mut clock, 1, 1, 0), Ok(Received::Blocked));
    ipc.th[1] = TState::RecvBlocked { ep: OTHER, h: 1, land: 0 };
    assert_eq!(send(&t, &mut ipc, &mut clock, 0, 1, Msg::EMPTY, false), Ok(Sent::Blocked));
    assert_eq!(ipc.th[1], TState::RecvBlocked { ep: OTHER, h: 1, land: 0 });
    assert!(ipc.inbox[1].is_none());
}

#[test]
fn a_sender_blocked_on_another_generation_is_not_taken() {
    let (t, mut ipc) = world(2);
    let mut clock = 1;
    assert_eq!(send(&t, &mut ipc, &mut clock, 0, 1, Msg::EMPTY, false), Ok(Sent::Blocked));
    let stale = TState::SendBlocked { ep: OTHER, h: 1, badge: 0, msg: Msg::EMPTY, call: false };
    ipc.th[0] = stale;
    assert_eq!(receive(&t, &mut ipc, &mut clock, 1, 1, 0), Ok(Received::Blocked));
    assert_eq!(ipc.th[0], stale);
    assert!(ipc.inbox[1].is_none());
}

#[test]
fn a_receiver_blocked_on_another_generation_is_not_handed_a_capability() {
    let (mut t, mut ipc) = world(2);
    let mut clock = 1;
    t[0].slots[1].as_mut().unwrap().rights |= RIGHT_GRANT;
    t[0].slots[2] = t[0].slots[1];
    assert_eq!(receive(&t, &mut ipc, &mut clock, 1, 1, 3), Ok(Received::Blocked));
    ipc.th[1] = TState::RecvBlocked { ep: OTHER, h: 1, land: 3 };
    assert_eq!(transfer(&mut t, &ipc, &mut clock, 0, 1, 2), Err(IpcError::NoReceiver));
    assert!(t[1].slots[3].is_none(), "nothing landed in the stale receiver");
}
