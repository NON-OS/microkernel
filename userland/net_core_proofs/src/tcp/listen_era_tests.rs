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

//! A listener handle carries the era of its table, as a connection handle
//! does (handles/table.rs), so a handle of a table forgotten since names
//! nothing, not the listener that took its slot next. Before, listener
//! handles were the slot alone, and every listener's owner is net.sockets,
//! so the owner check could not refuse an old one.

use super::handles_table::Handles;
use super::listeners::table::{Listeners, LISTENER_BASE};

type T = Listeners<u32, 2, 2>;
const SOCKETS: u32 = 7;

#[test]
fn a_handle_from_before_a_forget_names_nothing_after_it() {
    let mut t = T::new();
    t.begin_era(0x0123);
    let old = t.open(SOCKETS, 2222, 100).expect("open");
    assert!(T::is_listener(old));
    t.forget_all();
    let new = t.open(SOCKETS, 80, 101).expect("the same slot again");
    assert_eq!(old & 0xffff, new & 0xffff, "the slot was reused");
    assert_ne!(old, new, "under another era");
    assert!(t.get_mut(old, SOCKETS).is_none(), "the old handle reaches nothing");
    assert!(t.close(old, SOCKETS).is_none(), "nor closes the new listener");
    assert!(t.get_mut(new, SOCKETS).is_some());
}

#[test]
fn every_listener_taken_out_leaves_its_handles_dead() {
    let mut t = T::new();
    t.begin_era(9);
    let old = t.open(SOCKETS, 2222, 100).expect("open");
    assert_eq!(t.take_all(), vec![100]);
    let new = t.open(SOCKETS, 2222, 102).expect("listened again");
    assert!(t.get_mut(old, SOCKETS).is_none());
    assert_ne!(t.era(), 9);
    assert_eq!(new >> 16 & 0x3fff, u32::from(t.era()));
}

#[test]
fn an_era_never_reaches_the_bits_that_mark_a_listener() {
    let mut t = T::new();
    t.begin_era(u16::MAX);
    let h = t.open(SOCKETS, 1, 1).expect("open");
    assert_eq!(h & 0xc000_0000, LISTENER_BASE, "still a listener handle");
    let mut c: Handles<u32, 4> = Handles::new();
    c.begin_era(u16::MAX);
    let conn = c.alloc(SOCKETS, 5).expect("a connection");
    assert!(!T::is_listener(conn), "a connection of any era is not a listener");
    assert_eq!(conn >> 16, u32::from(c.era()));
}
