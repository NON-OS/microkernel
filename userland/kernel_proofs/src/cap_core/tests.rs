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


use super::core_rule::{step, Call, Cap, CapError, SlotRef, Table};

fn tables(n: usize) -> Vec<Table> {
    (0..n).map(|_| Table::new(u64::MAX, 64)).collect()
}

fn root(t: &mut [Table], pid: usize, h: usize, rights: u16) {
    t[pid].slots[h] = Some(Cap { object: 7, kind: 3, class: 2, rights, badge: 0, parent: None, born: 0 });
}

fn at(t: &[Table], pid: usize, h: usize) -> Option<Cap> {
    t[pid].slots[h]
}

#[test]
fn a_copy_never_widens_rights() {
    let mut t = tables(1);
    let mut clock = 1;
    root(&mut t, 0, 1, 0b0110);
    assert_eq!(step(&mut t, &mut clock, 0, Call::Copy { src: 1, dst: 2, rights: 0b0111 }),
        Err(CapError::RightsGrow));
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
    assert_eq!(step(&mut t, &mut clock, 0, Call::Mint { src: 1, dst: 2, rights: 0xF, badge: 9 }), Ok(()));
    assert_eq!(step(&mut t, &mut clock, 0, Call::Mint { src: 2, dst: 3, rights: 0xF, badge: 4 }),
        Err(CapError::AlreadyBadged));
    assert_eq!(step(&mut t, &mut clock, 0, Call::Copy { src: 2, dst: 3, rights: 0x1 }), Ok(()));
    assert_eq!(at(&t, 0, 3).unwrap().badge, 9, "a copy keeps the badge");
}

#[test]
fn only_an_endpoint_or_a_notification_is_minted() {
    let mut t = tables(1);
    let mut clock = 1;
    t[0].slots[1] = Some(Cap { object: 7, kind: 5, class: 2, rights: 0xF, badge: 0, parent: None, born: 0 });
    assert_eq!(step(&mut t, &mut clock, 0, Call::Mint { src: 1, dst: 2, rights: 0xF, badge: 9 }),
        Err(CapError::NotMintable));
    assert_eq!((at(&t, 0, 2), clock), (None, 1), "a refused mint writes nothing");
    t[0].slots[1] = Some(Cap { object: 7, kind: 4, class: 2, rights: 0xF, badge: 0, parent: None, born: 0 });
    assert_eq!(step(&mut t, &mut clock, 0, Call::Mint { src: 1, dst: 2, rights: 0xF, badge: 9 }), Ok(()));
    assert_eq!(step(&mut t, &mut clock, 0, Call::Copy { src: 1, dst: 3, rights: 0xF }), Ok(()),
        "a copy of any kind is allowed");
}

#[test]
fn a_table_takes_only_the_classes_its_mask_admits() {
    let mut t = tables(1);
    let mut clock = 1;
    root(&mut t, 0, 1, 0xF);
    t[0].mask = !(1 << 2);
    assert_eq!(step(&mut t, &mut clock, 0, Call::Copy { src: 1, dst: 2, rights: 0xF }),
        Err(CapError::ClassDenied));
    assert_eq!(step(&mut t, &mut clock, 0, Call::Mint { src: 1, dst: 2, rights: 0xF, badge: 1 }),
        Err(CapError::ClassDenied));
    assert_eq!(step(&mut t, &mut clock, 0, Call::Move { src: 1, dst: 2 }), Err(CapError::ClassDenied));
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
    assert_eq!(step(&mut t, &mut clock, 0, Call::Copy { src: 0, dst: 2, rights: 1 }), Err(CapError::BadHandle));
    assert_eq!(step(&mut t, &mut clock, 1, Call::Delete { slot: 1 }), Err(CapError::NoCaller));
    assert_eq!(step(&mut t, &mut clock, 9, Call::Delete { slot: 1 }), Err(CapError::NoCaller));
    assert_eq!(clock, 1, "a refused call does not tick");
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
    t[1].slots[4] = Some(Cap { parent: Some(SlotRef { pid: 0, handle: 3 }), born: clock, ..at(&t, 0, 3).unwrap() });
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
    assert_eq!(at(&t, 0, 5).unwrap().parent, Some(SlotRef { pid: 0, handle: 1 }), "relinked to the grandparent");
    step(&mut t, &mut clock, 0, Call::Revoke { slot: 1 }).unwrap();
    assert_eq!((at(&t, 0, 5), at(&t, 0, 6)), (None, None));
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
