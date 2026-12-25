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
//! A bond's name in BONDS: the name heard for the peer being connected is
//! kept for the bond once the link runs on it, a link made with none heard
//! keeps the one it had, and FORGET drops it with the bond. Held in memory
//! only: the bond store never sees a name.

use super::bond_tests::body;
use super::fixture::{ask, board, bonded, KB, MOUSE};
use crate::nbtc::ops::*;
use crate::nbtc::who::Caller::Settings;
use nonos_bt_proto::{Bonds, Name};

fn names(b: &mut super::fixture::TestBoard) -> Vec<Vec<u8>> {
    let (status, list) = ask(b, Settings, OP_BONDS, &[], 0);
    assert_eq!(status, E_OK);
    let list = Bonds::read(&list).expect("a BONDS reply Settings reads");
    (0..list.len()).map(|i| list.get(i).unwrap().name.as_bytes().to_vec()).collect()
}

#[test]
fn the_name_heard_is_kept_for_the_bond_the_link_runs_on() {
    let mut b = board();
    bonded(&mut b, KB, true);
    bonded(&mut b, MOUSE, false);
    assert_eq!(names(&mut b), [b"".to_vec(), b"".to_vec()], "none heard yet");
    b.heard_name = Name::new(b"Desk keyboard");
    b.linked(KB, true);
    assert_eq!(names(&mut b), [b"Desk keyboard".to_vec(), b"".to_vec()]);
    b.linked(KB, false);
    assert_eq!(names(&mut b)[0], b"Desk keyboard", "a link with no name heard keeps it");
    b.heard_name = Name::new(b"Desk keyboard 2");
    b.linked(KB, false);
    assert_eq!(names(&mut b)[0], b"Desk keyboard 2", "the latest name heard");
}

#[test]
fn forget_drops_the_name_with_the_bond() {
    let mut b = board();
    bonded(&mut b, KB, true);
    b.heard_name = Name::new(b"Desk keyboard");
    b.linked(KB, true);
    assert_eq!(ask(&mut b, Settings, OP_FORGET, &body(KB), 0).0, E_OK);
    assert!(b.names.is_empty());
    bonded(&mut b, KB, true);
    assert_eq!(names(&mut b), [b"".to_vec()], "paired again, it is named again when heard");
}
