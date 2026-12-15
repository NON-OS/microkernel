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

//! A thread killed while its spawn yields never drops its `Hold`
//! (from_vfs/load/child_place.rs): its teardown gives back every place it
//! holds (child_pending.rs, `forget`). Each place has a ticket of its own,
//! so a `Hold` dropped late never gives back a place taken since, by a
//! pid handed out again or by anyone.

use super::child_pending::{Pending, PLACES};
use super::child_place::{still, Refused};
use super::pending_tests::{take, tool};
use spin::Mutex;
use std::mem::forget;

#[test]
fn a_holder_torn_down_without_its_drop_gives_its_place_back() {
    let table = Mutex::new(Pending::new());
    forget(take(&table, 7, 70, 0, tool).expect("free"));
    let kept = take(&table, 7, 71, 0, tool).expect("another thread of 7");
    assert_eq!(table.lock().count(7), 2, "the killed spawn left its place held");
    assert_eq!(table.lock().forget(70), 1);
    assert_eq!(table.lock().count(7), 1, "the place of 71 is kept");
    assert_eq!(table.lock().held_by(70), 0);
    drop(kept);
    assert_eq!(table.lock().count(7), 0);
}

#[test]
fn a_full_table_of_torn_down_holders_is_left_empty() {
    let table = Mutex::new(Pending::new());
    for t in 0..PLACES as u32 {
        forget(take(&table, t % 64, 1000 + t, 0, |_| false).expect("free"));
    }
    assert_eq!(take(&table, 5000, 5000, 0, tool).err(), Some(Refused::Full));
    for t in 0..PLACES as u32 {
        assert_eq!(table.lock().forget(1000 + t), 1);
    }
    assert_eq!((0..64).map(|p| table.lock().count(p)).sum::<usize>(), 0);
    let fresh: Vec<_> = (0..PLACES as u32).map(|p| take(&table, p, p, 0, tool)).collect();
    assert!(fresh.iter().all(Result::is_ok), "every place is free again");
}

#[test]
fn a_pid_handed_out_again_starts_at_zero() {
    let table = Mutex::new(Pending::new());
    for _ in 0..4 {
        forget(take(&table, 77, 77, 0, tool).expect("a tool, four places"));
    }
    assert_eq!(take(&table, 77, 77, 0, tool).err(), Some(Refused::Bound(4)));
    assert_eq!(table.lock().forget(77), 4);
    assert_eq!(table.lock().count(77), 0);
    let again: Vec<_> = (0..4).map(|_| take(&table, 77, 77, 0, tool)).collect();
    assert!(again.iter().all(Result::is_ok), "the new 77 holds its own four");
}

#[test]
fn a_drop_after_the_teardown_gives_nothing_back_twice() {
    let table = Mutex::new(Pending::new());
    let late = take(&table, 7, 70, 0, tool).expect("free");
    assert_eq!(table.lock().forget(70), 1);
    let other = take(&table, 7, 71, 3, tool).expect("three live, one held");
    drop(late);
    assert_eq!(table.lock().count(7), 1, "the place of 71 is not given back");
    assert_eq!(take(&table, 7, 72, 3, tool).err(), Some(Refused::Bound(4)), "71 counts");
    assert!(still(&other, || 3, tool));
}

#[test]
fn a_late_drop_of_a_pid_handed_out_again_keeps_the_new_place() {
    let table = Mutex::new(Pending::new());
    let old = take(&table, 77, 77, 0, tool).expect("the first 77");
    assert_eq!(table.lock().forget(77), 1);
    let new = take(&table, 77, 77, 0, tool).expect("the second 77");
    drop(old);
    assert_eq!(table.lock().count(new.parent()), 1, "the place of the new 77 is held");
    assert!(still(&new, || 0, tool));
}

#[test]
fn a_place_its_teardown_gave_back_is_not_asked_again() {
    let table = Mutex::new(Pending::new());
    let mine = take(&table, 7, 70, 0, tool).expect("free");
    assert!(still(&mine, || 0, tool));
    table.lock().forget(70);
    assert!(!still(&mine, || 0, tool), "the second step refuses a dead thread");
}
