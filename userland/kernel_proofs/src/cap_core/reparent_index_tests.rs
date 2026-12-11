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

//! H-56: Move and Delete over a derivation index that no longer matches the
//! parent fields. Before the guard, reparent re-pointed a stranger the
//! index named, or looped for ever; now the index is made again once and
//! the call completes, moving exactly the children of the slot.

use super::core_rule::{step, Call, Cap, SlotRef, Table};

fn tables(n: usize) -> Vec<Table> {
    (0..n).map(|_| Table::new(u64::MAX, 64)).collect()
}

fn root(t: &mut [Table], pid: usize, h: usize) {
    t[pid].slots[h] = Some(Cap { object: 7, kind: 3, class: 2, rights: 0xF, badge: 0, parent: None, born: 0 });
}

/// Slot 1 roots 2, which roots 3; pid 1 holds a stranger at 9. Slot 2
/// list is then made to name the stranger.
fn broken() -> (Vec<Table>, u64) {
    let mut t = tables(2);
    let mut clock = 1;
    root(&mut t, 0, 1);
    root(&mut t, 1, 9);
    step(&mut t, &mut clock, 0, Call::Copy { src: 1, dst: 2, rights: 0xF }).unwrap();
    step(&mut t, &mut clock, 0, Call::Copy { src: 2, dst: 3, rights: 0x7 }).unwrap();
    super::core_rule::links::rebuild(&mut t);
    t[0].links[2].first = Some(SlotRef { pid: 1, handle: 9 });
    (t, clock)
}

fn whole(t: &[Table]) {
    let mut bad = Vec::new();
    super::index_inv::check(t, &mut bad);
    assert!(bad.is_empty(), "the index is whole again: {bad:?}");
}

#[test]
fn a_delete_over_a_wrong_index_moves_only_the_slots_children() {
    let (mut t, mut clock) = broken();
    step(&mut t, &mut clock, 0, Call::Delete { slot: 2 }).unwrap();
    assert_eq!(t[0].slots[2], None);
    assert_eq!(t[1].slots[9].unwrap().parent, None, "the stranger is not re-pointed");
    assert_eq!(t[0].slots[3].unwrap().parent, Some(SlotRef { pid: 0, handle: 1 }), "3 hangs off 1");
    whole(&t);
}

#[test]
fn a_move_over_a_wrong_index_moves_only_the_slots_children() {
    let (mut t, mut clock) = broken();
    step(&mut t, &mut clock, 0, Call::Move { src: 2, dst: 5 }).unwrap();
    assert_eq!(t[0].slots[2], None);
    assert!(t[0].slots[5].is_some());
    assert_eq!(t[1].slots[9].unwrap().parent, None, "the stranger is not re-pointed");
    assert_eq!(t[0].slots[3].unwrap().parent, Some(SlotRef { pid: 0, handle: 5 }), "3 follows the move");
    whole(&t);
}
