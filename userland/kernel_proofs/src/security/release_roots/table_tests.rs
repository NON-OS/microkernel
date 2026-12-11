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

//! The table of roots (table.rs): sixteen, full refuses, nothing evicted,
//! and a release root never widened into a whole one or removed with one.

use super::release_rule::{Pin, Refusal, CONSOLE_RESERVED, MAX_RELEASE, MAX_ROOTS};
use super::table::{Table, TABLE};

fn pin(caps: u64) -> Pin {
    Pin { caps, release: 1, app: [b'a'; 32], app_len: 1 }
}

fn root(i: usize) -> [u8; 32] {
    [i as u8 + 1; 32]
}

fn empty() -> Table {
    let t = Table { roots: TABLE.lock().roots };
    for s in t.roots.iter() {
        assert!(!s.used, "the kernel table starts empty");
    }
    t
}

/// Every release slot held, then every console slot.
fn filled() -> Table {
    let mut t = empty();
    for i in 0..MAX_RELEASE {
        assert_eq!(t.insert_pinned(root(i), pin(1)), Ok(i as u8));
    }
    for i in MAX_RELEASE..MAX_ROOTS {
        assert_eq!(t.insert(root(i)), Some(i as u8));
    }
    t
}

#[test]
fn the_thirteenth_release_is_refused_while_a_console_root_still_enrols() {
    assert_eq!((MAX_ROOTS, CONSOLE_RESERVED, MAX_RELEASE), (16, 4, 12));
    let mut t = empty();
    for i in 0..12 {
        assert_eq!(t.insert_pinned(root(i), pin(1)), Ok(i as u8));
    }
    assert!(t.release_full() && !t.is_full());
    assert_eq!(t.insert_pinned(root(12), pin(1)), Err(Refusal::Full));
    for i in 12..16 {
        assert_eq!(t.insert(root(i)), Some(i as u8), "a console slot was taken");
    }
    assert!(t.is_full());
    // A removed release frees a slot for a release again.
    assert_eq!(t.remove_pinned(&root(0)), Some(pin(1)));
    assert_eq!(t.insert_pinned([0xEE; 32], pin(1)), Ok(0));
}

#[test]
fn whole_roots_may_take_every_slot_and_then_no_release_enrols() {
    let mut t = empty();
    for i in 0..MAX_ROOTS {
        assert_eq!(t.insert(root(i)), Some(i as u8));
    }
    assert!(t.release_full());
    assert_eq!(t.insert_pinned([0xEE; 32], pin(1)), Err(Refusal::Full));
}

#[test]
fn a_full_table_refuses_and_evicts_nothing() {
    let mut t = filled();
    assert!(t.is_full());
    let before: Vec<[u8; 32]> = t.roots.iter().map(|s| s.root).collect();
    assert_eq!(t.insert_pinned([0xEE; 32], pin(1)), Err(Refusal::Full));
    assert_eq!(t.insert([0xEE; 32]), None);
    let after: Vec<[u8; 32]> = t.roots.iter().map(|s| s.root).collect();
    assert_eq!(before, after, "a root was evicted");
}

#[test]
fn a_held_root_is_never_enrolled_twice_in_either_form() {
    let mut t = filled();
    assert_eq!(t.remove_pinned(&root(5)), Some(pin(1)));
    assert_eq!(t.insert_pinned(root(0), pin(1)), Err(Refusal::Taken));
    // The console path does not widen a release root into a whole one.
    assert_eq!(t.insert(root(0)), None);
    assert_eq!(t.insert([0xEE; 32]), Some(5));
    assert_eq!(t.insert([0xEE; 32]), Some(5), "a second slot for one root");
    assert_eq!(t.insert_pinned([0xEE; 32], pin(1)), Err(Refusal::Taken));
}

#[test]
fn whole_and_release_roots_are_removed_each_by_their_own_call() {
    let mut t = filled();
    assert_eq!(t.remove_pinned(&root(2)), Some(pin(1)));
    assert_eq!(t.insert([0xEE; 32]), Some(2));
    t.remove(&root(3));
    assert_eq!(t.find(&root(3)), Some(3), "a whole remove took a release root");
    assert_eq!(t.remove_pinned(&[0xEE; 32]), None, "a pinned remove took a whole root");
    t.remove(&[0xEE; 32]);
    assert_eq!(t.find(&[0xEE; 32]), None);
    assert_eq!(t.remove_pinned(&root(3)), Some(pin(1)));
    assert_eq!(t.find(&root(3)), None);
}

#[test]
fn only_a_release_root_is_found_with_its_pin() {
    let mut t = filled();
    assert_eq!(t.pinned(&root(4)), Some((4, pin(1))));
    assert_eq!(t.remove_pinned(&root(4)), Some(pin(1)));
    assert_eq!(t.pinned(&root(4)), None);
    assert_eq!(t.insert([0xEE; 32]), Some(4));
    assert_eq!(t.pinned(&[0xEE; 32]), None, "a whole root found as a release");
}
