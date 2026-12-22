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

//! A revoke over a bent derivation index that would lead the walk astray:
//! an entry naming another process's child, a loop of first children, a
//! loop of parents outside the revoked slot. Each ends as a revoke over a
//! whole index does, clearing exactly the descendants.

use super::core_rule::{step, Call, Cap, SlotRef, Table};

fn tables(n: usize) -> Vec<Table> {
    (0..n).map(|_| Table::new(u64::MAX, 64)).collect()
}

fn root(t: &mut [Table], pid: usize, h: usize) {
    let c = Cap { object: 7, kind: 3, class: 2, rights: 0xF, badge: 0, parent: None, born: 0 };
    t[pid].slots[h] = Some(c);
}

/// Slot 1 of pid 0 with a child at 2 and a grandchild at 3; pid 1 holds a
/// root at 9 with a child at 4. The index matches until a test bends it.
fn family() -> (Vec<Table>, u64) {
    let mut t = tables(2);
    let mut clock = 1;
    root(&mut t, 0, 1);
    root(&mut t, 1, 9);
    step(&mut t, &mut clock, 0, Call::Copy { src: 1, dst: 2, rights: 0xF }).unwrap();
    step(&mut t, &mut clock, 0, Call::Copy { src: 2, dst: 3, rights: 0x7 }).unwrap();
    step(&mut t, &mut clock, 1, Call::Copy { src: 9, dst: 4, rights: 0x7 }).unwrap();
    super::core_rule::links::rebuild(&mut t);
    (t, clock)
}

fn revoked_exactly(t: &mut [Table], clock: &mut u64) {
    step(t, clock, 0, Call::Revoke { slot: 1 }).unwrap();
    assert!(t[1].slots[9].is_some() && t[1].slots[4].is_some(), "pid 1 keeps both");
    assert_eq!((t[0].slots[2], t[0].slots[3]), (None, None), "every descendant is cleared");
}

#[test]
fn an_index_entry_naming_a_strangers_child_clears_no_stranger() {
    let (mut t, mut clock) = family();
    t[0].links[1].first = Some(SlotRef { pid: 1, handle: 4 });
    revoked_exactly(&mut t, &mut clock);
}

#[test]
fn a_cycle_of_first_children_runs_out_of_walk_and_is_rebuilt() {
    let (mut t, mut clock) = family();
    t[0].links[3].first = Some(SlotRef { pid: 0, handle: 2 });
    revoked_exactly(&mut t, &mut clock);
}

#[test]
fn a_cycle_of_parents_outside_the_slot_is_never_taken_for_descent() {
    let (mut t, mut clock) = family();
    let (x, y) = (SlotRef { pid: 1, handle: 5 }, SlotRef { pid: 1, handle: 6 });
    for (s, p) in [(x, y), (y, x)] {
        let mut c = t[1].slots[9].unwrap();
        c.parent = Some(p);
        t[1].slots[s.handle as usize] = Some(c);
    }
    t[0].links[1].first = Some(x);
    step(&mut t, &mut clock, 0, Call::Revoke { slot: 1 }).unwrap();
    assert!(t[1].slots[5].is_some() && t[1].slots[6].is_some(), "the strangers stay");
    assert_eq!((t[0].slots[2], t[0].slots[3]), (None, None), "every descendant is cleared");
}
