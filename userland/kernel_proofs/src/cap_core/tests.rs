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

//! Derived capabilities (core::step): a copy never widens rights, a
//! badge is set once, and only an endpoint or a notification is minted.

use super::core_rule::{step, Call, Cap, CapError, SlotRef, Table};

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
fn a_copy_never_widens_rights() {
    let mut t = tables(1);
    let mut clock = 1;
    root(&mut t, 0, 1, 0b0110);
    assert_eq!(
        step(&mut t, &mut clock, 0, Call::Copy { src: 1, dst: 2, rights: 0b0111 }),
        Err(CapError::RightsGrow)
    );
    assert_eq!(at(&t, 0, 2), None, "a refused call writes nothing");
    assert_eq!(step(&mut t, &mut clock, 0, Call::Copy { src: 1, dst: 2, rights: 0b0010 }), Ok(()));
    let k = at(&t, 0, 2).unwrap();
    assert_eq!((k.rights, k.parent), (0b0010, Some(SlotRef { pid: 0, handle: 1 })));
}

#[test]
fn a_badge_is_set_once() {
    let mut t = tables(1);
    let mut clock = 1;
    root(&mut t, 0, 1, 0xF);
    assert_eq!(
        step(&mut t, &mut clock, 0, Call::Mint { src: 1, dst: 2, rights: 0xF, badge: 9 }),
        Ok(())
    );
    assert_eq!(
        step(&mut t, &mut clock, 0, Call::Mint { src: 2, dst: 3, rights: 0xF, badge: 4 }),
        Err(CapError::AlreadyBadged)
    );
    assert_eq!(step(&mut t, &mut clock, 0, Call::Copy { src: 2, dst: 3, rights: 0x1 }), Ok(()));
    assert_eq!(at(&t, 0, 3).unwrap().badge, 9, "a copy keeps the badge");
}

#[test]
fn only_an_endpoint_or_a_notification_is_minted() {
    let mut t = tables(1);
    let mut clock = 1;
    t[0].slots[1] =
        Some(Cap { object: 7, kind: 5, class: 2, rights: 0xF, badge: 0, parent: None, born: 0 });
    assert_eq!(
        step(&mut t, &mut clock, 0, Call::Mint { src: 1, dst: 2, rights: 0xF, badge: 9 }),
        Err(CapError::NotMintable)
    );
    assert_eq!((at(&t, 0, 2), clock), (None, 1), "a refused mint writes nothing");
    t[0].slots[1] =
        Some(Cap { object: 7, kind: 4, class: 2, rights: 0xF, badge: 0, parent: None, born: 0 });
    assert_eq!(
        step(&mut t, &mut clock, 0, Call::Mint { src: 1, dst: 2, rights: 0xF, badge: 9 }),
        Ok(())
    );
    assert_eq!(
        step(&mut t, &mut clock, 0, Call::Copy { src: 1, dst: 3, rights: 0xF }),
        Ok(()),
        "a copy of any kind is allowed"
    );
}
