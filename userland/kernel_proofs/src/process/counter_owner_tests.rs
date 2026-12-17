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

//! Two live ids 256 apart shared a counter slot: each was charged the
//! events of the other, the teardown of one zeroed the other, and a
//! process read the counts of another in its own entry of the list.

use core::cell::Cell;
use std::collections::HashSet;

use super::counter_owner::Owners;

const N: usize = 256;

/// A counter table on `Owners`, charged and read the way the kernel tables are.
struct Table {
    owners: Owners<N>,
    counts: [Cell<u64>; N],
}

impl Table {
    fn new() -> Self {
        Self { owners: Owners::empty(), counts: core::array::from_fn(|_| Cell::new(0)) }
    }
    fn cell(&self, pid: u32) -> &Cell<u64> {
        &self.counts[Owners::<N>::slot(pid)]
    }
    fn claim(&self, pid: u32, live: &HashSet<u32>) -> bool {
        self.owners.claim(pid, |p| live.contains(&p), || self.cell(pid).set(0))
    }
    fn charge(&self, pid: u32) {
        if self.owners.holds(pid) {
            self.cell(pid).set(self.cell(pid).get() + 1);
        }
    }
    fn read(&self, pid: u32) -> u64 {
        if self.owners.holds(pid) {
            self.cell(pid).get()
        } else {
            0
        }
    }
    fn clear(&self, pid: u32) {
        self.owners.release(pid, || self.cell(pid).set(0));
    }
}

#[test]
fn two_live_ids_on_one_slot_never_share_counts() {
    let t = Table::new();
    let live: HashSet<u32> = [5, 261].into();
    assert!(t.claim(5, &live));
    assert!(!t.claim(261, &live), "a slot another live id holds was taken");
    t.charge(5);
    t.charge(5);
    t.charge(261);
    assert_eq!(t.read(5), 2);
    assert_eq!(t.read(261), 0, "an id read the counts of the id holding its slot");
}

#[test]
fn the_teardown_of_one_id_leaves_the_counts_of_the_holder() {
    let t = Table::new();
    let live: HashSet<u32> = [5, 261].into();
    t.claim(5, &live);
    t.charge(5);
    t.clear(261);
    assert_eq!(t.read(5), 1, "a teardown zeroed another id");
    assert!(t.owners.holds(5));
}

#[test]
fn a_slot_whose_holder_ended_is_claimed_again_from_zero() {
    let t = Table::new();
    t.claim(5, &[5].into());
    t.charge(5);
    assert!(t.claim(261, &[261].into()), "the slot of an ended id stayed held");
    assert_eq!(t.read(261), 0, "a new id began with the counts of the old");
    assert_eq!(t.read(5), 0);
}

#[test]
fn a_released_slot_is_free_and_zero() {
    let t = Table::new();
    let live: HashSet<u32> = [5, 261].into();
    t.claim(5, &live);
    t.charge(5);
    t.clear(5);
    assert!(!t.owners.holds(5));
    assert!(t.claim(261, &live));
    assert_eq!(t.read(261), 0);
}

#[test]
fn an_id_claimed_again_starts_from_zero() {
    let t = Table::new();
    let live: HashSet<u32> = [5].into();
    t.claim(5, &live);
    t.charge(5);
    assert!(t.claim(5, &live));
    assert_eq!(t.read(5), 0);
}

#[test]
fn id_zero_is_never_an_owner() {
    let t = Table::new();
    assert!(!t.claim(0, &HashSet::new()));
    t.charge(0);
    assert!(!t.owners.holds(0));
    assert_eq!(t.read(0), 0);
}
