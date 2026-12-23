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

//! How far a revoke reaches (core::revoke): every descendant in every
//! table, through a delete or a move between, and nothing else.

use super::core_rule::{step, Call, Cap, SlotRef, Table};

fn tables(n: usize) -> Vec<Table> {
    (0..n).map(|_| Table::new(u64::MAX, 64)).collect()
}

fn root(t: &mut [Table], pid: usize, h: usize, rights: u16) {
    t[pid].slots[h] =
        Some(Cap { object: 7, kind: 3, class: 2, rights, badge: 0, parent: None, born: 0 });
}

fn at(t: &[Table], pid: usize, h: usize) -> Option<Cap> {
    t[pid].slots[h]
}

#[test]
fn revoke_reaches_every_descendant_in_every_table_and_keeps_its_source() {
    let mut t = tables(2);
    let mut clock = 1;
    root(&mut t, 0, 1, 0xF);
    root(&mut t, 1, 9, 0xF);
    step(&mut t, &mut clock, 0, Call::Copy { src: 1, dst: 2, rights: 0xF }).unwrap();
    step(&mut t, &mut clock, 0, Call::Copy { src: 2, dst: 3, rights: 0x7 }).unwrap();
    // A grandchild placed in another table, as an IPC transfer would.
    t[1].slots[4] = Some(Cap {
        parent: Some(SlotRef { pid: 0, handle: 3 }),
        born: clock,
        ..at(&t, 0, 3).unwrap()
    });
    // Built by hand: the derivation index made again from the parents.
    super::core_rule::links::rebuild(&mut t);
    clock += 1;
    step(&mut t, &mut clock, 0, Call::Revoke { slot: 1 }).unwrap();
    assert!(at(&t, 0, 1).is_some(), "the revoked slot stays");
    assert_eq!((at(&t, 0, 2), at(&t, 0, 3), at(&t, 1, 4)), (None, None, None));
    assert!(at(&t, 1, 9).is_some(), "an unrelated capability stays");
}

#[test]
fn delete_and_move_hide_no_descendant_from_a_revoke() {
    let mut t = tables(1);
    let mut clock = 1;
    root(&mut t, 0, 1, 0xF);
    step(&mut t, &mut clock, 0, Call::Copy { src: 1, dst: 2, rights: 0xF }).unwrap();
    step(&mut t, &mut clock, 0, Call::Copy { src: 2, dst: 3, rights: 0xF }).unwrap();
    step(&mut t, &mut clock, 0, Call::Move { src: 3, dst: 5 }).unwrap();
    step(&mut t, &mut clock, 0, Call::Copy { src: 5, dst: 6, rights: 0x1 }).unwrap();
    step(&mut t, &mut clock, 0, Call::Delete { slot: 2 }).unwrap();
    assert_eq!(
        at(&t, 0, 5).unwrap().parent,
        Some(SlotRef { pid: 0, handle: 1 }),
        "relinked to the grandparent"
    );
    step(&mut t, &mut clock, 0, Call::Revoke { slot: 1 }).unwrap();
    assert_eq!((at(&t, 0, 5), at(&t, 0, 6)), (None, None));
}
