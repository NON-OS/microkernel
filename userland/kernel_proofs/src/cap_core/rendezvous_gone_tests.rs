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

//! Endpoint calls when a party goes (core::rendezvous): an unread
//! message, an owed reply or a deleted slot leaves no thread on a queue.

use super::core_rule::ipc::IpcError;
use super::core_rule::life::run;
use super::core_rule::member::{join, leave};
use super::core_rule::rendezvous::{poll, receive, reply, send, stirred, Polled};
use super::core_rule::waits::Refused;
use super::core_rule::Call;
use super::rendezvous_world::*;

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
    assert_eq!(
        reply(&mut h, S, KS, 22, msg(2)),
        Err(Refused::Ipc(IpcError::NoRight)),
        "another thread owes it nothing"
    );
}

#[test]
fn a_delete_elsewhere_cancels_no_thread_whose_slot_still_holds() {
    let mut h = world();
    send(&mut h, C, KC, CT, 1, msg(1), false, 0).unwrap();
    assert_eq!(run(&mut h, S, KS, Call::Copy { src: 1, dst: 3, rights: 1 }), Ok(()));
    assert_eq!(run(&mut h, S, KS, Call::Delete { slot: 3 }), Ok(()));
    assert!(
        run(&mut h, C, KC, Call::Move { src: 1, dst: 1 }).is_err(),
        "a refused step cancels nothing"
    );
    assert_eq!(stirred(&h), Vec::<u32>::new());
    assert_eq!(poll(&mut h, C, KC, CT), Polled::Pending, "still waits through its slot");
}
