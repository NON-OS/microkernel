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
//! delivery wakes, and how a woken call ends.

use super::core_rule::ipc::IpcError;
use super::core_rule::life::run;
use super::core_rule::rendezvous::{poll, receive, reply, send, Now, Polled, Went};
use super::core_rule::waits::Refused;
use super::core_rule::Call;
use super::rendezvous_world::*;

#[test]
fn a_send_waits_for_a_receiver_and_the_receive_wakes_it() {
    let mut h = world();
    assert_eq!(
        send(&mut h, C, KC, CT, 1, msg(5), false, 0),
        Ok(Went { now: Now::Wait, wake: None })
    );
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
    assert_eq!(
        send(&mut h, C, KC, CT, 1, msg(9), false, 0),
        Ok(Went { now: Now::Done(None), wake: Some(ST) })
    );
    match poll(&mut h, S, KS, ST) {
        Polled::Done(Some(g)) => assert_eq!((g.d.badge, g.d.msg), (7, msg(9))),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_call_gets_the_one_reply() {
    let mut h = world();
    receive(&mut h, S, KS, ST, 1, 0).unwrap();
    assert_eq!(
        send(&mut h, C, KC, CT, 1, msg(1), true, 0),
        Ok(Went { now: Now::Wait, wake: Some(ST) })
    );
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
    assert_eq!(
        send(&mut h, C, KC, CT2, 1, msg(2), false, 0).unwrap().now,
        Now::Wait,
        "a second thread blocks too"
    );
    assert_eq!(
        send(&mut h, C, KC, CT, 1, msg(3), false, 0),
        Err(Refused::Busy),
        "a thread is in one call at a time"
    );
    assert_eq!(
        run(&mut h, C, KC, Call::Copy { src: 1, dst: 2, rights: 1 }),
        Ok(()),
        "the leader steps its table"
    );
    let first = receive(&mut h, S, KS, ST, 1, 0).unwrap();
    assert_eq!(first.wake, Some(CT), "first come, first served");
    let second = receive(&mut h, S, KS, ST, 1, 0).unwrap();
    assert_eq!(second.wake, Some(CT2));
    assert_eq!(
        (poll(&mut h, C, KC, CT), poll(&mut h, C, KC, CT2)),
        (Polled::Done(None), Polled::Done(None))
    );
}
