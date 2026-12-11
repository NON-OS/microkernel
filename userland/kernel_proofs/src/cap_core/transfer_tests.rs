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

//! A capability carried over an endpoint (Formal.Cap.Step.transfer), and a
//! revoke waking the threads blocked through a slot it cleared
//! (Formal.Cap.cancelGone).

use super::core_rule::ipc::{cancel_gone, receive, send, transfer, Ipc, IpcError, Msg, Received, Sent, TState, RIGHT_GRANT, RIGHT_RECV, RIGHT_SEND};
use super::core_rule::{step, Call, Cap, SlotRef, Table, KIND_ENDPOINT};

fn world(n: usize) -> (Vec<Table>, Ipc) {
    let mut t: Vec<Table> = (0..n).map(|_| Table::new(u64::MAX, 8)).collect();
    for x in t.iter_mut() {
        x.slots[1] = Some(Cap { object: 3, kind: KIND_ENDPOINT, class: 2, rights: RIGHT_SEND | RIGHT_RECV | RIGHT_GRANT, badge: 0, parent: None, born: 0 });
    }
    t[0].slots[2] = Some(Cap { object: 40, kind: 4, class: 5, rights: 0x3, badge: 9, parent: None, born: 0 });
    (t, Ipc::new(n, 8))
}

#[test]
fn a_granted_capability_lands_derived_where_the_receiver_named() {
    let (mut t, mut ipc) = world(2);
    let mut clock = 10;
    assert_eq!(receive(&t, &mut ipc, &mut clock, 1, 1, 6), Ok(Received::Blocked));
    assert_eq!(transfer(&mut t, &ipc, &mut clock, 0, 1, 2), Ok(1));
    let got = t[1].slots[6].unwrap();
    assert_eq!((got.object, got.rights, got.badge, got.born), (40, 0x3, 9, 11));
    assert_eq!(got.parent, Some(SlotRef { pid: 0, handle: 2 }));
    assert!(t[0].slots[2].is_some(), "the sender keeps its own");
    assert!(matches!(ipc.th[1], TState::RecvBlocked { .. }), "the message comes with the send");
    assert_eq!(send(&t, &mut ipc, &mut clock, 0, 1, Msg::EMPTY, false), Ok(Sent::Delivered { to: 1 }));
}

#[test]
fn a_transfer_with_nowhere_to_land_is_refused_and_changes_nothing() {
    let (mut t, mut ipc) = world(3);
    let mut clock = 10;
    assert_eq!(transfer(&mut t, &ipc, &mut clock, 0, 1, 2), Err(IpcError::NoReceiver));
    receive(&t, &mut ipc, &mut clock, 1, 1, 0).unwrap();
    assert_eq!(transfer(&mut t, &ipc, &mut clock, 0, 1, 2), Err(IpcError::NoLanding), "landing 0 takes none");
    let (mut t, mut ipc) = world(3);
    receive(&t, &mut ipc, &mut clock, 1, 1, 1).unwrap();
    assert_eq!(transfer(&mut t, &ipc, &mut clock, 0, 1, 2), Err(IpcError::NoLanding), "an occupied slot");
    let (mut t, mut ipc) = world(3);
    t[1].mask = 1 << 2;
    receive(&t, &mut ipc, &mut clock, 1, 1, 6).unwrap();
    assert_eq!(transfer(&mut t, &ipc, &mut clock, 0, 1, 2), Err(IpcError::NoLanding), "class 5 not admitted");
    t[0].slots[1] = Some(Cap { rights: RIGHT_SEND, ..t[0].slots[1].unwrap() });
    let before = (t[1].slots.clone(), clock);
    assert_eq!(transfer(&mut t, &ipc, &mut clock, 0, 1, 2), Err(IpcError::NoRight), "no Grant");
    assert_eq!((t[1].slots.clone(), clock), before);
}

#[test]
fn revoking_the_source_takes_back_what_was_transferred() {
    let (mut t, mut ipc) = world(2);
    let mut clock = 10;
    receive(&t, &mut ipc, &mut clock, 1, 1, 6).unwrap();
    transfer(&mut t, &ipc, &mut clock, 0, 1, 2).unwrap();
    step(&mut t, &mut clock, 0, Call::Revoke { slot: 2 }).unwrap();
    assert_eq!(t[1].slots[6], None);
}

#[test]
fn a_thread_blocked_through_a_cleared_slot_runs_again_and_leaves_its_queue() {
    let (mut t, mut ipc) = world(4);
    let mut clock = 10;
    for p in [1, 2, 3] {
        receive(&t, &mut ipc, &mut clock, p, 1, 0).unwrap();
    }
    step(&mut t, &mut clock, 2, Call::Delete { slot: 1 }).unwrap();
    assert_eq!(cancel_gone(&t, &mut ipc), 1);
    assert_eq!(ipc.th[2], TState::Running);
    assert!(matches!(ipc.th[1], TState::RecvBlocked { .. }) && matches!(ipc.th[3], TState::RecvBlocked { .. }));
    assert_eq!(send(&t, &mut ipc, &mut clock, 0, 1, Msg::EMPTY, false), Ok(Sent::Delivered { to: 1 }));
    assert_eq!(send(&t, &mut ipc, &mut clock, 0, 1, Msg::EMPTY, false), Ok(Sent::Delivered { to: 3 }), "2 is off the queue");
    assert_eq!(send(&t, &mut ipc, &mut clock, 0, 1, Msg::EMPTY, false), Ok(Sent::Blocked));
    assert_eq!(cancel_gone(&t, &mut ipc), 0, "nothing else to wake");
}
