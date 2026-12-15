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

//! The place a spawn holds for its child (from_vfs/load/child_pending.rs):
//! counted with the live children under one lock, given back on drop, and
//! asked again by the second step of the tool form without itself.

use super::child_bounds::refused;
use super::child_pending::{reserve, still, Pending, IN_FLIGHT};
use spin::Mutex;

/// A tool: four live children at once (child_bounds.rs).
fn tool(sum: usize) -> bool {
    refused(sum, 1, true)
}

#[test]
fn a_held_place_counts_until_it_is_dropped() {
    let table = Mutex::new(Pending::new());
    let a = reserve(&table, 7, || 2, tool).expect("two live, one held");
    let b = reserve(&table, 7, || 2, tool).expect("two live, two held");
    assert_eq!(table.lock().count(7), 2);
    assert_eq!(reserve(&table, 7, || 2, tool).err(), Some(4), "the sum is refused");
    drop(a);
    assert_eq!(table.lock().count(7), 1);
    let c = reserve(&table, 7, || 2, tool).expect("a place given back is free");
    drop((b, c));
    assert_eq!(table.lock().count(7), 0);
}

#[test]
fn the_places_of_one_parent_never_count_against_another() {
    let table = Mutex::new(Pending::new());
    let held: Vec<_> = (0..4).map(|_| reserve(&table, 7, || 0, tool).expect("7")).collect();
    assert!(reserve(&table, 7, || 0, tool).is_err());
    assert!(reserve(&table, 8, || 0, tool).is_ok(), "8 holds nothing yet");
    drop(held);
    assert_eq!(table.lock().count(7), 0);
}

#[test]
fn a_full_table_refuses_a_new_parent_and_keeps_admitting_a_held_one() {
    let table = Mutex::new(Pending::new());
    let held: Vec<_> =
        (0..IN_FLIGHT as u32).map(|p| reserve(&table, p, || 0, |_| false).expect("free")).collect();
    assert_eq!(reserve(&table, 9999, || 0, |_| false).err(), Some(0), "no entry is left");
    let more = reserve(&table, 3, || 0, |_| false).expect("3 has an entry");
    assert_eq!(table.lock().count(3), 2);
    drop((held, more));
    assert!(reserve(&table, 9999, || 0, |_| false).is_ok());
}

#[test]
fn asked_again_a_place_counts_the_others_and_not_itself() {
    let table = Mutex::new(Pending::new());
    let mine = reserve(&table, 7, || 3, tool).expect("three live, this one held");
    assert!(still(&mine, || 3, tool), "three live and this one is four");
    let other = reserve(&table, 7, || 2, tool).expect("one child ended");
    assert!(!still(&mine, || 3, tool), "three live and another held is four");
    drop(other);
    assert!(still(&mine, || 3, tool));
    assert!(!still(&mine, || 4, tool), "a child installed meanwhile by another");
}

#[test]
fn the_live_children_are_counted_with_the_places_under_one_lock() {
    let table = Mutex::new(Pending::new());
    let locked = std::cell::Cell::new(false);
    let live = || {
        locked.set(table.try_lock().is_none());
        0
    };
    let hold = reserve(&table, 7, live, |n| {
        assert!(table.try_lock().is_none(), "the bound is asked under the lock");
        tool(n)
    });
    assert!(hold.is_ok());
    assert!(locked.get(), "no place can be taken between the count and the take");
}
