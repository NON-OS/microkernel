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

//! Endpoint calls ended early (core::rendezvous): by a revoke, the end
//! of a server, giving up or the end of the thread, losing no message.

use super::core_rule::life::run;
use super::core_rule::member::leave;
use super::core_rule::rendezvous::{give_up, poll, receive, send, stirred, Now, Polled};
use super::core_rule::Call;
use super::rendezvous_world::*;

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
    assert_eq!(
        send(&mut h, C, KC, CT, 1, msg(5), false, 0).unwrap().now,
        Now::Wait,
        "no receiver left on the queue"
    );
}

#[test]
fn a_thread_ending_inside_a_call_frees_its_process() {
    let mut h = world();
    send(&mut h, C, KC, CT, 1, msg(1), false, 0).unwrap();
    assert!(!leave(&mut h, C, KC, CT));
    assert!(h.ipc.queues.iter().all(|q| q.head.is_none()), "off the queue");
    assert_eq!(send(&mut h, C, KC, CT2, 1, msg(2), false, 0).unwrap().now, Now::Wait);
    let got = receive(&mut h, S, KS, ST, 1, 0).unwrap();
    assert!(
        matches!(got.now, Now::Done(Some(g)) if g.d.msg == msg(2)),
        "the ended thread's message is gone"
    );
}
