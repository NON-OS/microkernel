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

//! The table of local admissions of the boot (ADR 0003, check 9): an entry
//! after a start, compared exactly, 64 kept with the oldest dropped first.

use super::admitted::{Admissions, MAX_ADMITTED};

fn m(i: u8) -> [u8; 32] {
    [i; 32]
}

#[test]
fn an_empty_table_holds_nothing() {
    assert!(!Admissions::new().holds(&m(1), 0x41));
}

#[test]
fn a_start_is_held_for_exactly_its_measurement_and_caps() {
    let mut t = Admissions::new();
    t.record(m(1), 0x41);
    assert!(t.holds(&m(1), 0x41));
    assert!(!t.holds(&m(1), 0x40), "fewer caps than the tag");
    assert!(!t.holds(&m(1), 0x43), "more caps than the tag");
    assert!(!t.holds(&m(2), 0x41), "another program");
}

#[test]
fn the_table_keeps_sixty_four_and_drops_the_oldest() {
    let mut t = Admissions::new();
    for i in 0..MAX_ADMITTED as u8 {
        t.record(m(i), 1);
    }
    assert!((0..MAX_ADMITTED as u8).all(|i| t.holds(&m(i), 1)));
    t.record(m(200), 1);
    assert!(!t.holds(&m(0), 1), "the oldest went first");
    assert!(t.holds(&m(1), 1) && t.holds(&m(200), 1));
}
