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

//! Tables sized at creation: a handle at or past the end of a table names no
//! slot, a table never grows past `SLOTS`, and a revoke reaches every
//! descendant across tables of different sizes.

use super::core_rule::{step, Call, Cap, CapError, SlotRef, Table, SLOTS};

fn cap(parent: Option<SlotRef>, born: u64) -> Option<Cap> {
    Some(Cap { object: 7, kind: 3, class: 2, rights: 0xF, badge: 0, parent, born })
}

#[test]
fn a_handle_past_the_tables_end_names_no_slot() {
    let mut t = vec![Table::new(u64::MAX, 8)];
    let mut clock = 1;
    t[0].slots[7] = cap(None, 0);
    for call in [
        Call::Copy { src: 7, dst: 8, rights: 1 },
        Call::Copy { src: 8, dst: 6, rights: 1 },
        Call::Mint { src: 7, dst: 4095, rights: 1, badge: 9 },
        Call::Move { src: 7, dst: 8 },
        Call::Delete { slot: 8 },
        Call::Revoke { slot: 4095 },
    ] {
        assert_eq!(step(&mut t, &mut clock, 0, call), Err(CapError::BadHandle), "{call:?}");
    }
    assert_eq!(clock, 1, "a refused call does not tick");
    assert_eq!(step(&mut t, &mut clock, 0, Call::Copy { src: 7, dst: 6, rights: 1 }), Ok(()));
}

#[test]
fn a_table_is_as_long_as_asked_and_never_past_slots() {
    assert_eq!(Table::new(0, 0).slots.len(), 0);
    assert_eq!(Table::new(0, 16).slots.len(), 16);
    assert_eq!(Table::new(0, SLOTS).slots.len(), SLOTS);
    assert_eq!(Table::new(0, SLOTS + 1).slots.len(), SLOTS);
    assert_eq!(Table::new(0, usize::MAX).slots.len(), SLOTS);
    assert!(Table::new(3, 16).live && Table::new(3, 16).mask == 3);
    assert!(!Table::EMPTY.live && Table::EMPTY.slots.is_empty());
}

#[test]
fn a_table_of_one_slot_holds_nothing() {
    let mut t = vec![Table::new(u64::MAX, 1)];
    let mut clock = 1;
    assert_eq!(step(&mut t, &mut clock, 0, Call::Delete { slot: 1 }), Err(CapError::BadHandle));
}

#[test]
fn revoke_reaches_descendants_in_tables_of_every_size() {
    let mut t = vec![Table::new(u64::MAX, 4), Table::new(u64::MAX, SLOTS), Table::new(u64::MAX, 2), Table::EMPTY];
    let mut clock = 10;
    let a = SlotRef { pid: 0, handle: 1 };
    t[0].slots[1] = cap(None, 0);
    t[0].slots[3] = cap(Some(a), 1);
    t[1].slots[4095] = cap(Some(SlotRef { pid: 0, handle: 3 }), 2);
    t[2].slots[1] = cap(Some(SlotRef { pid: 1, handle: 4095 }), 3);
    t[1].slots[7] = cap(None, 4);
    // Built by hand: the derivation index made again from the parents.
    super::core_rule::links::rebuild(&mut t);
    assert_eq!(step(&mut t, &mut clock, 0, Call::Revoke { slot: 1 }), Ok(()));
    assert_eq!((t[0].slots[3], t[1].slots[4095], t[2].slots[1]), (None, None, None));
    assert!(t[0].slots[1].is_some(), "the revoked slot stays");
    assert!(t[1].slots[7].is_some(), "an unrelated capability stays");
    assert_eq!(clock, 11);
}

#[test]
fn a_small_table_costs_its_slots_not_the_maximum() {
    let per_slot = core::mem::size_of::<Option<Cap>>();
    assert_eq!(per_slot, 40);
    assert_eq!(Table::new(0, 32).slots.capacity() * per_slot, 1_280);
    assert_eq!(SLOTS * per_slot, 163_840);
}
