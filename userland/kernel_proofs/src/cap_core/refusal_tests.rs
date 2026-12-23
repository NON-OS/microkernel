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

//! What a table step refuses (core::step): a class its mask does not
//! admit, handle zero, a dead caller and an occupied destination, each
//! refused without writing anything.

use super::core_rule::{step, Call, Cap, CapError, Table};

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
fn a_table_takes_only_the_classes_its_mask_admits() {
    let mut t = tables(1);
    let mut clock = 1;
    root(&mut t, 0, 1, 0xF);
    t[0].mask = !(1 << 2);
    assert_eq!(
        step(&mut t, &mut clock, 0, Call::Copy { src: 1, dst: 2, rights: 0xF }),
        Err(CapError::ClassDenied)
    );
    assert_eq!(
        step(&mut t, &mut clock, 0, Call::Mint { src: 1, dst: 2, rights: 0xF, badge: 1 }),
        Err(CapError::ClassDenied)
    );
    assert_eq!(
        step(&mut t, &mut clock, 0, Call::Move { src: 1, dst: 2 }),
        Err(CapError::ClassDenied)
    );
    assert_eq!((at(&t, 0, 2), clock), (None, 1), "a refused call writes nothing");
    t[0].mask = 1 << 2;
    assert_eq!(step(&mut t, &mut clock, 0, Call::Copy { src: 1, dst: 2, rights: 0xF }), Ok(()));
    assert_eq!(at(&t, 0, 2).unwrap().class, 2, "a derived copy keeps its class");
}

#[test]
fn handle_zero_and_dead_callers_are_refused() {
    let mut t = tables(2);
    t[1].live = false;
    let mut clock = 1;
    root(&mut t, 0, 1, 1);
    assert_eq!(
        step(&mut t, &mut clock, 0, Call::Copy { src: 0, dst: 2, rights: 1 }),
        Err(CapError::BadHandle)
    );
    assert_eq!(step(&mut t, &mut clock, 1, Call::Delete { slot: 1 }), Err(CapError::NoCaller));
    assert_eq!(step(&mut t, &mut clock, 9, Call::Delete { slot: 1 }), Err(CapError::NoCaller));
    assert_eq!(clock, 1, "a refused call does not tick");
}

#[test]
fn an_occupied_destination_is_refused() {
    let mut t = tables(1);
    let mut clock = 1;
    root(&mut t, 0, 1, 1);
    root(&mut t, 0, 2, 1);
    let before = (at(&t, 0, 1), at(&t, 0, 2));
    assert_eq!(step(&mut t, &mut clock, 0, Call::Move { src: 1, dst: 2 }), Err(CapError::Occupied));
    assert_eq!((at(&t, 0, 1), at(&t, 0, 2)), before);
}
