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
use super::tally::Tally;

#[test]
fn a_reason_is_said_once_however_often_it_is_given() {
    let mut t = Tally::new();
    let said = (0..500).filter(|_| t.refused('d')).count();
    assert_eq!(said, 1);
    assert_eq!(t.answered().collect::<Vec<_>>(), [('d', 499)]);
}

#[test]
fn each_reason_has_its_own_line_and_count_whatever_their_order() {
    let mut t = Tally::new();
    let said: String = "dndnnbdd".chars().filter(|&c| t.refused(c)).collect();
    assert_eq!(said, "dnb");
    assert_eq!(t.answered().collect::<Vec<_>>(), [('d', 3), ('n', 2)]);
}

#[test]
fn after_an_answer_the_reason_is_said_again() {
    let mut t = Tally::new();
    assert!(t.refused('d'));
    assert_eq!(t.answered().count(), 0, "a refusal said and not repeated has no count");
    assert!(t.refused('d'));
    assert!(!t.refused('d'));
    assert_eq!(t.answered().collect::<Vec<_>>(), [('d', 1)]);
    assert_eq!(t.answered().count(), 0);
}

#[test]
fn a_reason_with_no_room_left_is_said_each_time() {
    let mut t = Tally::new();
    assert!((0..16).all(|n| t.refused(n)));
    assert!(t.refused(99) && t.refused(99));
    assert!(!t.refused(3));
}

#[test]
fn the_store_read_counts_each_refusal_and_each_answer() {
    let src = std::fs::read_to_string("../../src/syscall/microkernel/store_read.rs").unwrap();
    let flat: String = src.split_whitespace().collect();
    let line = "crate::log::warn!(\"[STORE-RD]lba{}refused:{:?}\",lba,e);";
    assert_eq!(flat.matches(line).count(), 1);
    assert!(flat.contains(&format!("ifREFUSED.lock().refused(e){{{line}}}")));
    let good = &flat[flat.find(line).unwrap()..];
    assert!(good.contains("answered();"), "a read that succeeds ends the count");
}
