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

//! The bytes a call holds (capsule_load/held_bytes.rs): within the rule of
//! hold.rs beside the others, given back on drop, and by the teardown of
//! its thread when a kill lands while its copy yields and the drop never
//! runs. Each record has a ticket of its own: a drop after the teardown
//! gives back nothing twice, and a pid handed out again starts at zero.

use super::bounds::{hold_admitted, own_admitted, CALL_MAX, IN_FLIGHT_MAX, OWN_MAX};
use super::held_bytes::{reserve, Held, Ledger, CALLS};
use spin::Mutex;
use std::mem::forget;

/// `bytes` for `thread`, its own process, alive, on a heap that is never short.
fn take(ledger: &Mutex<Ledger>, thread: u32, bytes: usize) -> Option<Held<'_>> {
    take_in(ledger, thread, thread, bytes)
}

/// `bytes` for `thread` of process `group`, as hold.rs asks.
fn take_in(ledger: &Mutex<Ledger>, thread: u32, group: u32, bytes: usize) -> Option<Held<'_>> {
    let admitted = |now, own| hold_admitted(now, bytes, usize::MAX, 0) && own_admitted(own, bytes);
    reserve(ledger, thread, group, || true, bytes, admitted)
}

#[test]
fn the_bytes_held_are_bounded_and_given_back_on_drop() {
    let ledger = Mutex::new(Ledger::new());
    let a = take(&ledger, 70, CALL_MAX).expect("one call at its bound");
    let b = take(&ledger, 71, CALL_MAX).expect("two");
    assert_eq!(ledger.lock().sum(), IN_FLIGHT_MAX);
    assert!(take(&ledger, 72, 1).is_none(), "past IN_FLIGHT_MAX");
    drop(a);
    assert!(take(&ledger, 72, CALL_MAX).is_some());
    drop(b);
    assert_eq!(ledger.lock().sum(), 0);
}

#[test]
fn a_thread_killed_while_its_copy_yields_gives_its_bytes_back() {
    let ledger = Mutex::new(Ledger::new());
    for t in 0..2 {
        forget(take(&ledger, 70 + t, CALL_MAX).expect("at the bound"));
    }
    assert!(take(&ledger, 80, 1).is_none(), "two killed calls hold every byte");
    ledger.lock().forget(70);
    ledger.lock().forget(71);
    assert_eq!(ledger.lock().sum(), 0);
    assert!(take(&ledger, 80, CALL_MAX).is_some());
}

#[test]
fn a_full_ledger_of_killed_calls_is_left_empty() {
    let ledger = Mutex::new(Ledger::new());
    for t in 0..CALLS as u32 {
        forget(take(&ledger, 1000 + t, 1).expect("a record free"));
    }
    assert!(take(&ledger, 5000, 1).is_none(), "every record held");
    assert!(take(&ledger, 5000, 0).is_some(), "a call of no bytes holds no record");
    (0..CALLS as u32).for_each(|t| ledger.lock().forget(1000 + t));
    assert_eq!(ledger.lock().sum(), 0);
    assert!(take(&ledger, 5000, 1).is_some());
}

#[test]
fn a_drop_after_the_teardown_gives_nothing_back_twice() {
    let ledger = Mutex::new(Ledger::new());
    let late = take(&ledger, 70, CALL_MAX).expect("free");
    ledger.lock().forget(70);
    let other = take(&ledger, 71, CALL_MAX).expect("free again");
    drop(late);
    assert_eq!(ledger.lock().sum(), CALL_MAX, "the bytes of 71 stay held");
    drop(other);
}

#[test]
fn a_pid_handed_out_again_starts_at_zero() {
    let ledger = Mutex::new(Ledger::new());
    let old = take(&ledger, 77, CALL_MAX).expect("the first 77");
    ledger.lock().forget(77);
    assert_eq!(ledger.lock().held_by(77), 0);
    let new = take(&ledger, 77, 4096).expect("the second 77");
    drop(old);
    assert_eq!(ledger.lock().held_by(77), 4096, "the late drop keeps the new bytes");
    drop(new);
    assert_eq!(ledger.lock().sum(), 0);
}

#[test]
fn a_thread_torn_down_already_holds_nothing_and_each_ask_is_under_the_lock() {
    let ledger = Mutex::new(Ledger::new());
    assert!(reserve(&ledger, 70, 70, || false, 1, |_, _| true).is_none());
    assert_eq!(ledger.lock().sum(), 0);
    let locked = std::cell::Cell::new(0);
    let alive = || {
        locked.set(locked.get() + usize::from(ledger.try_lock().is_none()));
        true
    };
    let admitted = |_, _| {
        locked.set(locked.get() + usize::from(ledger.try_lock().is_none()));
        true
    };
    assert!(reserve(&ledger, 70, 70, alive, 1, admitted).is_some());
    assert_eq!(locked.get(), 2, "the asks and the take under one lock");
}

#[test]
fn one_process_holds_its_share_and_leaves_the_rest_to_another() {
    let ledger = Mutex::new(Ledger::new());
    // Two threads of process 70: together they hold one call's worth.
    let a = take_in(&ledger, 70, 70, OWN_MAX / 2).expect("the first thread");
    let b = take_in(&ledger, 71, 70, OWN_MAX - OWN_MAX / 2).expect("the second");
    assert!(take_in(&ledger, 72, 70, 1).is_none(), "a third thread of 70 finds its share full");
    assert_eq!(ledger.lock().held_by_group(70), OWN_MAX);
    // Another process still has a whole call's room beside it.
    let c = take_in(&ledger, 80, 80, OWN_MAX).expect("another process");
    assert_eq!(ledger.lock().sum(), IN_FLIGHT_MAX);
    // A thread's teardown gives its part back to its process.
    ledger.lock().forget(71);
    assert!(take_in(&ledger, 72, 70, 1).is_some(), "room again once 71 is gone");
    drop((a, b, c));
}

const HOLD: &str = include_str!("../../../../src/syscall/microkernel/capsule_load/hold.rs");

#[test]
fn a_call_is_held_to_its_process_share_as_well_as_the_machines() {
    let group =
        HOLD.find("let group = crate::services::registry::caller_group()").expect("its process");
    let rule = HOLD.find("&& own_admitted(own, total)").expect("its share asked");
    let taken =
        HOLD.find("reserve(&LEDGER, thread, group, alive, total, admitted)").expect("the reserve");
    assert!(group < rule && rule < taken);
}
