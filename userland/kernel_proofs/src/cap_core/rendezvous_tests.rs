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

//! Endpoint calls for threads (core::rendezvous): who blocks, whom a
//! delivery wakes, how a woken call ends, and that a call ended by a
//! revoke, the end of a server, a deadline or the end of the thread loses no
//! message and leaves no thread on a queue.

use super::core_rule::ipc::{Msg, IpcError};
use super::core_rule::life::{open, run, Held};
use super::core_rule::make::{make, CLASS_IPC};
use super::core_rule::member::{join, leave};
use super::core_rule::rendezvous::{give_up, poll, receive, reply, send, stirred, Now, Polled, Went};
use super::core_rule::waits::Refused;
use super::core_rule::{Call, Cap, KIND_ENDPOINT};

const C: u32 = 1;
const KC: usize = 0xC000;
const CT: u32 = 11;
const CT2: u32 = 12;
const S: u32 = 2;
const KS: usize = 0x5000;
const ST: u32 = 21;

fn msg(w: u64) -> Msg {
    let mut m = Msg::EMPTY;
    m.words[0] = w;
    m.len = 8;
    m
}

/// S made an endpoint at its slot 1; C holds a send copy badged 7 at slot 1.
fn world() -> Held {
    let mut h = Held::new(0, 0);
    open(&mut h, C, KC, 1 << CLASS_IPC, 8);
    open(&mut h, S, KS, 1 << CLASS_IPC, 8);
    join(&mut h, C, KC, CT);
    join(&mut h, C, KC, CT2);
    join(&mut h, S, KS, ST);
    let id = make(&mut h, S, KS, KIND_ENDPOINT, 1).unwrap();
    h.tables[C as usize].slots[1] = Some(Cap { object: id, kind: KIND_ENDPOINT, class: CLASS_IPC, rights: 1, badge: 7, parent: None, born: 0 });
    h
}

#[test]
fn a_send_waits_for_a_receiver_and_the_receive_wakes_it() {
    let mut h = world();
    assert_eq!(send(&mut h, C, KC, CT, 1, msg(5), false, 0), Ok(Went { now: Now::Wait, wake: None }));
    assert_eq!(poll(&mut h, C, KC, CT), Polled::Pending);
    let got = receive(&mut h, S, KS, ST, 1, 0).unwrap();
    assert_eq!(got.wake, Some(CT));
    match got.now {
        Now::Done(Some(g)) => assert_eq!((g.d.badge, g.d.msg, g.landed), (7, msg(5), 0)),
        other => panic!("{other:?}"),
    }
    assert_eq!(poll(&mut h, C, KC, CT), Polled::Done(None));
    assert_eq!(poll(&mut h, C, KC, CT), Polled::Cancelled, "finished, no longer recorded");
}

#[test]
fn a_receive_waits_and_the_send_wakes_it_with_the_message() {
    let mut h = world();
    assert_eq!(receive(&mut h, S, KS, ST, 1, 0).unwrap().now, Now::Wait);
    assert_eq!(send(&mut h, C, KC, CT, 1, msg(9), false, 0), Ok(Went { now: Now::Done(None), wake: Some(ST) }));
    match poll(&mut h, S, KS, ST) {
        Polled::Done(Some(g)) => assert_eq!((g.d.badge, g.d.msg), (7, msg(9))),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_call_gets_the_one_reply() {
    let mut h = world();
    receive(&mut h, S, KS, ST, 1, 0).unwrap();
    assert_eq!(send(&mut h, C, KC, CT, 1, msg(1), true, 0), Ok(Went { now: Now::Wait, wake: Some(ST) }));
    assert!(matches!(poll(&mut h, S, KS, ST), Polled::Done(Some(_))));
    assert_eq!(poll(&mut h, C, KC, CT), Polled::Pending, "taken, not yet answered");
    assert_eq!(reply(&mut h, S, KS, ST, msg(2)), Ok(Some(CT)));
    match poll(&mut h, C, KC, CT) {
        Polled::Done(Some(g)) => assert_eq!((g.d.badge, g.d.msg), (0, msg(2))),
        other => panic!("{other:?}"),
    }
    assert_eq!(reply(&mut h, S, KS, ST, msg(3)), Err(Refused::Ipc(IpcError::NoRight)), "one reply");
}

#[test]
fn threads_of_one_process_block_at_once_and_its_table_steps_go_on() {
    let mut h = world();
    send(&mut h, C, KC, CT, 1, msg(1), false, 0).unwrap();
    assert_eq!(send(&mut h, C, KC, CT2, 1, msg(2), false, 0).unwrap().now, Now::Wait, "a second thread blocks too");
    assert_eq!(send(&mut h, C, KC, CT, 1, msg(3), false, 0), Err(Refused::Busy), "a thread is in one call at a time");
    assert_eq!(run(&mut h, C, KC, Call::Copy { src: 1, dst: 2, rights: 1 }), Ok(()), "the leader steps its table");
    let first = receive(&mut h, S, KS, ST, 1, 0).unwrap();
    assert_eq!(first.wake, Some(CT), "first come, first served");
    let second = receive(&mut h, S, KS, ST, 1, 0).unwrap();
    assert_eq!(second.wake, Some(CT2));
    assert_eq!((poll(&mut h, C, KC, CT), poll(&mut h, C, KC, CT2)), (Polled::Done(None), Polled::Done(None)));
}

#[test]
fn a_revoke_cancels_a_send_blocked_through_a_derived_capability() {
    let mut h = world();
    h.tables[C as usize].slots[1] = None;
    assert_eq!(run(&mut h, S, KS, Call::Copy { src: 1, dst: 2, rights: 1 }), Ok(()));
    // The copy reaches C as a transfer would: parent S slot 1.
    let k = h.tables[S as usize].slots[2].take().unwrap();
    h.tables[C as usize].slots[3] = Some(k);
    // Built by hand: the derivation index made again from the parents.
    super::core_rule::links::rebuild(&mut h.tables);
    send(&mut h, C, KC, CT, 3, msg(1), false, 0).unwrap();
    assert_eq!(run(&mut h, S, KS, Call::Revoke { slot: 1 }), Ok(()));
    assert_eq!(stirred(&h), vec![CT]);
    assert_eq!(poll(&mut h, C, KC, CT), Polled::Cancelled);
    assert!(h.ipc.queues.iter().all(|q| q.head.is_none()), "off the queue");
}

#[test]
fn a_server_ending_cancels_the_call_it_took() {
    let mut h = world();
    receive(&mut h, S, KS, ST, 1, 0).unwrap();
    send(&mut h, C, KC, CT, 1, msg(1), true, 0).unwrap();
    poll(&mut h, S, KS, ST);
    leave(&mut h, S, KS, ST);
    assert!(leave(&mut h, S, KS, S));
    assert_eq!(stirred(&h), vec![CT]);
    assert_eq!(poll(&mut h, C, KC, CT), Polled::Cancelled);
}

#[test]
fn giving_up_returns_a_delivery_that_landed_and_otherwise_leaves_the_queue() {
    let mut h = world();
    receive(&mut h, S, KS, ST, 1, 0).unwrap();
    send(&mut h, C, KC, CT, 1, msg(4), false, 0).unwrap();
    assert!(matches!(give_up(&mut h, S, KS, ST), Polled::Done(Some(_))), "not lost");
    receive(&mut h, S, KS, ST, 1, 0).unwrap();
    assert_eq!(give_up(&mut h, S, KS, ST), Polled::Pending);
    assert!(h.ipc.queues.iter().all(|q| q.head.is_none() && q.tail.is_none()), "off the queue");
    assert_eq!(send(&mut h, C, KC, CT, 1, msg(5), false, 0).unwrap().now, Now::Wait, "no receiver left on the queue");
}

#[test]
fn a_thread_ending_inside_a_call_frees_its_process() {
    let mut h = world();
    send(&mut h, C, KC, CT, 1, msg(1), false, 0).unwrap();
    assert!(!leave(&mut h, C, KC, CT));
    assert!(h.ipc.queues.iter().all(|q| q.head.is_none()), "off the queue");
    assert_eq!(send(&mut h, C, KC, CT2, 1, msg(2), false, 0).unwrap().now, Now::Wait);
    let got = receive(&mut h, S, KS, ST, 1, 0).unwrap();
    assert!(matches!(got.now, Now::Done(Some(g)) if g.d.msg == msg(2)), "the ended thread's message is gone");
}

#[test]
fn a_thread_ending_with_a_message_it_never_read_leaves_none_behind() {
    let mut h = world();
    receive(&mut h, S, KS, ST, 1, 0).unwrap();
    send(&mut h, C, KC, CT, 1, msg(6), false, 0).unwrap();
    leave(&mut h, S, KS, ST);
    assert!(h.ipc.inbox[ST as usize].is_none());
    assert_eq!(poll(&mut h, S, KS, ST), Polled::Cancelled);
}

#[test]
fn a_caller_ending_spends_the_reply_owed_to_it() {
    let mut h = world();
    receive(&mut h, S, KS, ST, 1, 0).unwrap();
    send(&mut h, C, KC, CT, 1, msg(1), true, 0).unwrap();
    poll(&mut h, S, KS, ST);
    leave(&mut h, C, KC, CT);
    assert_eq!(reply(&mut h, S, KS, ST, msg(2)), Err(Refused::Ipc(IpcError::NoRight)));
    assert!(h.ipc.inbox[CT as usize].is_none(), "no stale reply for the next receive");
}

#[test]
fn a_sibling_deleting_the_slot_a_thread_waits_through_cancels_its_call() {
    let mut h = world();
    send(&mut h, C, KC, CT, 1, msg(1), false, 0).unwrap();
    assert_eq!(run(&mut h, C, KC, Call::Delete { slot: 1 }), Ok(()));
    assert_eq!(stirred(&h), vec![CT]);
    assert_eq!(poll(&mut h, C, KC, CT), Polled::Cancelled);
    assert!(h.ipc.queues.iter().all(|q| q.head.is_none()), "off the queue");
}

#[test]
fn a_server_thread_ending_with_a_call_it_took_releases_the_caller() {
    let mut h = world();
    join(&mut h, S, KS, 22);
    receive(&mut h, S, KS, ST, 1, 0).unwrap();
    send(&mut h, C, KC, CT, 1, msg(1), true, 0).unwrap();
    poll(&mut h, S, KS, ST);
    assert!(!leave(&mut h, S, KS, ST), "the process runs on in its other threads");
    assert_eq!(stirred(&h), vec![CT]);
    assert_eq!(poll(&mut h, C, KC, CT), Polled::Cancelled);
    assert_eq!(reply(&mut h, S, KS, 22, msg(2)), Err(Refused::Ipc(IpcError::NoRight)), "another thread owes it nothing");
}

#[test]
fn a_delete_elsewhere_cancels_no_thread_whose_slot_still_holds() {
    let mut h = world();
    send(&mut h, C, KC, CT, 1, msg(1), false, 0).unwrap();
    assert_eq!(run(&mut h, S, KS, Call::Copy { src: 1, dst: 3, rights: 1 }), Ok(()));
    assert_eq!(run(&mut h, S, KS, Call::Delete { slot: 3 }), Ok(()));
    assert!(run(&mut h, C, KC, Call::Move { src: 1, dst: 1 }).is_err(), "a refused step cancels nothing");
    assert_eq!(stirred(&h), Vec::<u32>::new());
    assert_eq!(poll(&mut h, C, KC, CT), Polled::Pending, "still waits through its slot");
}
