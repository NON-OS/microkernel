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

//! The ARM of a client: a lost doorbell comes back in it, and what rose while a
//! doorbell was out, or came in the ARM reply of the net.core, reaches the waiter too.

use super::world::world;
use super::{arm_as, doorbell, rung, stream, watch_body, APP, CORE, WAITER};
use crate::watch::fan::token_of;
use crate::watch::serve;
use crate::watch::table::{Ready, READ, WRITE};

#[test]
fn a_doorbell_the_waiter_lost_comes_back_in_its_arm() {
    let _w = world();
    let key = stream(APP, 7);
    serve::watch(APP, &watch_body(key.handle, READ, 99, WAITER)).unwrap();
    serve::from_core(CORE, &doorbell(5, &[Ready { token: token_of(key), bits: READ }]));
    assert_eq!(rung().len(), 1);
    // The waiter was in a call when it landed: ARM(0) gets it again.
    assert_eq!(arm_as(WAITER, 0), vec![Ready { token: 99, bits: READ }]);
    // The ARM of Another thread holds nothing of those of WAITER.
    assert_eq!(arm_as(APP, 0), vec![]);
}

#[test]
fn what_rises_while_a_doorbell_is_out_comes_in_the_arm_reply() {
    let _w = world();
    let a = stream(APP, 7);
    let b = stream(APP, 8);
    serve::watch(APP, &watch_body(a.handle, READ, 1, WAITER)).unwrap();
    serve::watch(APP, &watch_body(b.handle, WRITE, 2, WAITER)).unwrap();
    serve::from_core(CORE, &doorbell(5, &[Ready { token: token_of(a), bits: READ }]));
    let seq = rung()[0].1;
    serve::from_core(CORE, &doorbell(6, &[Ready { token: token_of(b), bits: WRITE }]));
    assert!(rung().is_empty(), "one doorbell out per waiter");
    assert_eq!(arm_as(WAITER, seq), vec![Ready { token: 2, bits: WRITE }]);
}

#[test]
fn what_net_cores_arm_reply_carries_is_fanned_out_too() {
    let w = world();
    let a = stream(APP, 7);
    let b = stream(APP, 8);
    serve::watch(APP, &watch_body(a.handle, READ, 1, WAITER)).unwrap();
    serve::watch(APP, &watch_body(b.handle, READ, 2, WAITER)).unwrap();
    w.core.arms.lock().unwrap().push_back(vec![Ready { token: token_of(b), bits: READ }]);
    serve::from_core(CORE, &doorbell(5, &[Ready { token: token_of(a), bits: READ }]));
    let r = rung();
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].2, vec![Ready { token: 1, bits: READ }, Ready { token: 2, bits: READ }]);
}

#[test]
fn a_read_that_found_nothing_arms_the_next_rise() {
    let _w = world();
    let key = stream(APP, 7);
    serve::watch(APP, &watch_body(key.handle, READ, 99, WAITER)).unwrap();
    let up = |seq| doorbell(seq, &[Ready { token: token_of(key), bits: READ }]);
    serve::from_core(CORE, &up(5));
    let seq = rung()[0].1;
    arm_as(WAITER, seq);
    // Told once; without an E_AGAIN the next rise is not news.
    serve::from_core(CORE, &up(6));
    assert!(rung().is_empty());
    serve::rearm_after(key, READ);
    serve::from_core(CORE, &up(7));
    assert_eq!(rung().len(), 1);
}
