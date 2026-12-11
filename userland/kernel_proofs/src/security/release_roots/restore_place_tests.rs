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

//! Room and clash at op 14 (restore_rule.rs): a list loads whole or not at
//! all, a root already held or a table without room refuses it before any
//! root is placed, and every restored root is named to the record.

use super::release_rule::{MAX_RELEASE, MAX_ROOTS};
use super::restore_fixture::CEILING;
use super::restore_fixture::{empty, entries, held, pin, printable, sealed, snapshot, want};
use super::restore_rule::{each_restored, load, place_all, NOT_PLACED, NO_ROOM, RESTORED};
use super::table::Table;

fn refused_with(t: &mut Table, n: u8, why: &str) {
    let before = snapshot(t);
    let list = sealed(n);
    assert_eq!(load(t, &list, &want(&list), CEILING, printable).err(), Some(why));
    assert_eq!(snapshot(t), before, "a refused list changed the table");
}

#[test]
fn a_root_already_held_in_either_form_refuses_the_whole_list() {
    let (clash, _) = entries(3)[2];
    let mut whole = empty();
    assert!(whole.insert(clash).is_some());
    refused_with(&mut whole, 3, NO_ROOM);
    let mut pinned = empty();
    assert!(pinned.insert_pinned(clash, pin(9)).is_ok());
    refused_with(&mut pinned, 3, NO_ROOM);
}

#[test]
fn a_full_table_refuses_the_whole_list() {
    let mut t = empty();
    for i in 0..MAX_ROOTS as u8 {
        assert!(t.insert(held(i)).is_some());
    }
    refused_with(&mut t, 1, NO_ROOM);
}

#[test]
fn a_list_past_the_release_slots_left_is_refused_though_console_slots_are_free() {
    let mut t = empty();
    for i in 0..10 {
        assert!(t.insert_pinned(held(i), pin(i)).is_ok());
    }
    assert_eq!(MAX_RELEASE - t.releases(), 2);
    refused_with(&mut t, 3, NO_ROOM);
    let list = sealed(2);
    assert_eq!(load(&mut t, &list, &want(&list), CEILING, printable).map(|k| k.n), Ok(2));
}

#[test]
fn a_list_past_the_free_slots_is_refused() {
    let mut t = empty();
    for i in 0..12 {
        assert!(t.insert(held(i)).is_some());
    }
    refused_with(&mut t, 5, NO_ROOM);
}

#[test]
fn a_root_the_table_refuses_takes_out_every_root_placed_before_it() {
    let mut t = empty();
    for i in 0..10 {
        assert!(t.insert_pinned(held(i), pin(i)).is_ok());
    }
    let before = snapshot(&t);
    assert_eq!(place_all(&mut t, &entries(3)), Err(NOT_PLACED), "the third finds no room");
    assert_eq!(snapshot(&t), before, "a root was left placed");
    let twice = [entries(1)[0], entries(1)[0]];
    let mut e = empty();
    assert_eq!(place_all(&mut e, &twice), Err(NOT_PLACED), "the second is held");
    assert_eq!(e.releases(), 0);
    assert_eq!(place_all(&mut e, &entries(4)), Ok(()));
    assert_eq!(e.releases(), 4);
}

#[test]
fn every_restored_root_is_named_to_the_record_in_order() {
    let list = sealed(3);
    let kept = load(&mut empty(), &list, &want(&list), CEILING, printable).expect("a good list");
    let mut seen = Vec::new();
    each_restored(&kept, |app, release, root, caps| {
        seen.push((app.to_vec(), release, *root, caps))
    });
    let wanted: Vec<_> =
        entries(3).iter().map(|(r, p)| (p.app().to_vec(), p.release, *r, p.caps)).collect();
    assert_eq!(seen, wanted);
    assert_eq!(RESTORED, "restored");
}
