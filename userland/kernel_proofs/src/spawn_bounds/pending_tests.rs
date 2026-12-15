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

//! The place a spawn holds for its child (from_vfs/load/child_place.rs):
//! counted with the live children under one lock, given back on drop, and
//! asked again by the second step of the tool form without itself.

use super::child_bounds::refused;
use super::child_pending::{Pending, PLACES};
use super::child_place::{reserve, still, Asker, Hold, Refused};
use spin::Mutex;

/// A tool: four live children at once (child_bounds.rs).
pub(super) fn tool(sum: usize) -> bool {
    refused(sum, 1, true)
}

/// A place for `parent`, held by `thread`, which is alive.
pub(super) fn take(
    table: &Mutex<Pending>,
    parent: u32,
    thread: u32,
    live: usize,
    bound: fn(usize) -> bool,
) -> Result<Hold<'_>, Refused> {
    reserve(table, Asker { parent, thread }, || true, || live, bound)
}

fn open(_: usize) -> bool {
    false
}

#[test]
fn a_held_place_counts_until_it_is_dropped() {
    let table = Mutex::new(Pending::new());
    let a = take(&table, 7, 70, 2, tool).expect("two live, one held");
    let b = take(&table, 7, 71, 2, tool).expect("two live, two held");
    assert_eq!(table.lock().count(7), 2);
    assert_eq!(take(&table, 7, 72, 2, tool).err(), Some(Refused::Bound(4)), "the sum");
    drop(a);
    assert_eq!(table.lock().count(7), 1);
    let c = take(&table, 7, 72, 2, tool).expect("a place given back is free");
    drop((b, c));
    assert_eq!(table.lock().count(7), 0);
}

#[test]
fn the_places_of_one_parent_never_count_against_another() {
    let table = Mutex::new(Pending::new());
    let held: Vec<_> = (0..4).map(|t| take(&table, 7, 70 + t, 0, tool).expect("7")).collect();
    assert!(take(&table, 7, 80, 0, tool).is_err());
    assert!(take(&table, 8, 80, 0, tool).is_ok(), "8 holds nothing yet");
    drop(held);
    assert_eq!(table.lock().count(7), 0);
}

#[test]
fn a_full_table_refuses_every_parent_until_a_place_is_given_back() {
    let table = Mutex::new(Pending::new());
    let n = PLACES as u32;
    let mut held: Vec<_> = (0..n).map(|p| take(&table, p, p, 0, open).expect("free")).collect();
    assert_eq!(take(&table, 9999, 9999, 0, open).err(), Some(Refused::Full));
    assert_eq!(take(&table, 3, 9999, 0, open).err(), Some(Refused::Full), "held or not");
    held.truncate(PLACES - 1);
    let more = take(&table, 3, 9999, 0, open).expect("one place given back");
    assert_eq!(table.lock().count(3), 2);
    drop((held, more));
    assert_eq!((0..n).map(|p| table.lock().count(p)).sum::<usize>(), 0);
}

#[test]
fn a_holder_torn_down_already_holds_nothing() {
    let table = Mutex::new(Pending::new());
    let who = Asker { parent: 7, thread: 70 };
    assert_eq!(reserve(&table, who, || false, || 0, tool).err(), Some(Refused::Ended));
    assert_eq!(table.lock().count(7), 0);
    assert_eq!(table.lock().held_by(70), 0);
}

#[test]
fn asked_again_a_place_counts_the_others_and_not_itself() {
    let table = Mutex::new(Pending::new());
    let mine = take(&table, 7, 70, 3, tool).expect("three live, this one held");
    assert!(still(&mine, || 3, tool), "three live and this one is four");
    let other = take(&table, 7, 71, 2, tool).expect("one child ended");
    assert!(!still(&mine, || 3, tool), "three live and another held is four");
    drop(other);
    assert!(still(&mine, || 3, tool));
    assert!(!still(&mine, || 4, tool), "a child installed meanwhile by another");
}

#[test]
fn the_holder_and_the_live_children_are_asked_under_one_lock() {
    let table = Mutex::new(Pending::new());
    let (alive, counted) = (std::cell::Cell::new(false), std::cell::Cell::new(false));
    let who = Asker { parent: 7, thread: 70 };
    let ask = || {
        alive.set(table.try_lock().is_none());
        true
    };
    let live = || {
        counted.set(table.try_lock().is_none());
        0
    };
    let hold = reserve(&table, who, ask, live, |n| {
        assert!(table.try_lock().is_none(), "the bound is asked under the lock");
        tool(n)
    });
    assert!(hold.is_ok());
    assert!(alive.get() && counted.get(), "no place can be taken between the asks and the take");
}
