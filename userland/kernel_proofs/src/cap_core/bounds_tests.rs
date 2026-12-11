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

//! Table::new holds a table to SLOTS rows however many are asked for, with
//! one link a slot, every slot empty and every link NONE: the fresh tables
//! the Lean refinement (fresh_good) starts from.

use super::core_rule::links::Link;
use super::core_rule::{Table, SLOTS};

fn fresh(t: &Table, rows: usize) {
    assert!(t.live);
    assert_eq!((t.slots.len(), t.links.len()), (rows, rows));
    assert!(t.slots.iter().all(Option::is_none));
    assert!(t.links.iter().all(|l| *l == Link::NONE));
}

#[test]
fn a_table_asked_for_more_than_slots_has_slots() {
    fresh(&Table::new(1, SLOTS + 1), SLOTS);
    fresh(&Table::new(1, usize::MAX), SLOTS);
}

#[test]
fn a_table_within_slots_has_what_it_asked_for() {
    for rows in [0, 1, 2, 64, SLOTS - 1, SLOTS] {
        fresh(&Table::new(1, rows), rows);
    }
}
