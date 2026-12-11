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

//! Retries and endings: a full inbox and a failed ARM are tried again next
//! turn, and a waiter that ended or an UNWATCH leaves nothing to ring.

use nonos_libc::{end_pid, revive_all, set_send_answer};

use super::world::world;
use super::{doorbell, rung, stream, watch_body, APP, CORE, NTCP, WAITER};
use crate::sockets::SOCKETS;
use crate::watch::fan::token_of;
use crate::watch::serve;
use crate::watch::table::{Ready, HUP, READ};

#[test]
fn a_full_inbox_is_rung_again_next_turn_with_nothing_lost() {
    let _w = world();
    let key = stream(APP, 7);
    serve::watch(APP, &watch_body(key.handle, READ, 99, WAITER)).unwrap();
    set_send_answer(|_| -16);
    serve::from_core(CORE, &doorbell(5, &[Ready { token: token_of(key), bits: READ }]));
    assert!(rung().is_empty());
    assert!(serve::owed(), "a retry is owed");
    set_send_answer(|_| 0);
    serve::settle();
    let r = rung();
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].2, vec![Ready { token: 99, bits: READ }]);
    assert!(!serve::owed());
}

#[test]
fn a_waiter_thread_that_ended_takes_its_watches_with_it() {
    let _w = world();
    let key = stream(APP, 7);
    serve::watch(APP, &watch_body(key.handle, READ, 99, WAITER)).unwrap();
    end_pid(WAITER);
    serve::from_core(CORE, &doorbell(5, &[Ready { token: token_of(key), bits: READ }]));
    assert!(rung().is_empty());
    assert!(!serve::owed(), "nothing retried for a thread that is gone");
    revive_all();
    serve::from_core(CORE, &doorbell(6, &[Ready { token: token_of(key), bits: HUP }]));
    assert!(rung().is_empty(), "its watch went with it");
}

#[test]
fn a_failed_arm_to_net_core_is_sent_again_next_turn() {
    let w = world();
    let key = stream(APP, 7);
    serve::watch(APP, &watch_body(key.handle, READ, 99, WAITER)).unwrap();
    *w.core.arm_fails.lock().unwrap() = true;
    serve::from_core(CORE, &doorbell(5, &[Ready { token: token_of(key), bits: READ }]));
    assert_eq!(rung().len(), 1, "the client is rung all the same");
    assert!(serve::owed());
    *w.core.arm_fails.lock().unwrap() = false;
    w.core.seen.lock().unwrap().clear();
    serve::settle();
    let seen = w.core.seen.lock().unwrap().clone();
    assert_eq!(seen, vec![(NTCP, 13, 5u64.to_le_bytes().to_vec())], "the same seq, ARMed again");
    assert!(!serve::owed());
}

#[test]
fn unwatch_ends_both_hops_and_a_closing_socket_ends_this_one() {
    let w = world();
    let key = stream(APP, 7);
    serve::watch(APP, &watch_body(key.handle, READ, 99, WAITER)).unwrap();
    let sock = SOCKETS.with(key, |s| *s).unwrap();
    serve::unwatch(&sock, true);
    let seen = w.core.seen.lock().unwrap().clone();
    assert_eq!(seen.last().map(|(m, o, _)| (*m, *o)), Some((NTCP, 12)));
    serve::from_core(CORE, &doorbell(5, &[Ready { token: token_of(key), bits: READ }]));
    assert!(rung().is_empty());
    serve::watch(APP, &watch_body(key.handle, READ, 99, WAITER)).unwrap();
    w.core.seen.lock().unwrap().clear();
    serve::unwatch(&sock, false);
    assert!(w.core.seen.lock().unwrap().is_empty(), "the transport's close ends net.core's");
    serve::from_core(CORE, &doorbell(6, &[Ready { token: token_of(key), bits: READ }]));
    assert!(rung().is_empty());
}
