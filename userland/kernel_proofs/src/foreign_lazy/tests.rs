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

//! Spans added, cut and reprotected, and what each address then reads as.

use super::spans::{Spans, MOST};

const RW: u64 = 1;
const RO: u64 = 0;
const NONE: u64 = 4;

#[test]
fn a_span_covers_its_pages_and_nothing_past_them() {
    let mut s = Spans::default();
    assert!(s.add(0x1000, 0x5000, RW));
    assert_eq!(s.covers(0x0fff), None);
    assert_eq!(s.covers(0x1000), Some(RW));
    assert_eq!(s.covers(0x4fff), Some(RW));
    assert_eq!(s.covers(0x5000), None);
}

#[test]
fn an_unmap_in_the_middle_leaves_both_ends() {
    let mut s = Spans::default();
    s.add(0x1000, 0x9000, RW);
    s.cut(0x3000, 0x5000, None);
    assert_eq!(s.covers(0x2fff), Some(RW));
    assert_eq!(s.covers(0x3000), None);
    assert_eq!(s.covers(0x4fff), None);
    assert_eq!(s.covers(0x5000), Some(RW));
}

#[test]
fn a_protection_change_covers_only_its_part() {
    let mut s = Spans::default();
    s.add(0x1000, 0x9000, RW);
    s.cut(0x2000, 0x3000, Some(NONE));
    assert_eq!(s.covers(0x1000), Some(RW));
    assert_eq!(s.covers(0x2000), Some(NONE));
    assert_eq!(s.covers(0x3000), Some(RW));
    /* A change over a hole grants nothing. */
    s.cut(0x20000, 0x30000, Some(RW));
    assert_eq!(s.covers(0x20000), None);
}

#[test]
fn a_new_span_replaces_what_lay_under_it() {
    let mut s = Spans::default();
    s.add(0x1000, 0x9000, RW);
    s.add(0x4000, 0x6000, RO);
    assert_eq!(s.covers(0x3fff), Some(RW));
    assert_eq!(s.covers(0x4000), Some(RO));
    assert_eq!(s.covers(0x6000), Some(RW));
}

#[test]
fn pieces_of_one_mapping_meet_as_one_span() {
    let mut s = Spans::default();
    for i in 0..(MOST as u64 + 10) {
        assert!(s.add(0x100000 * i, 0x100000 * (i + 1), RW), "piece {i}");
    }
    assert_eq!(s.covers(0x100000 * MOST as u64), Some(RW));
}

#[test]
fn a_full_table_refuses_and_the_span_is_backed_at_once() {
    let mut s = Spans::default();
    for i in 0..MOST as u64 {
        assert!(s.add(0x2000 * i, 0x2000 * i + 0x1000, RW));
    }
    assert!(!s.add(0x2000 * MOST as u64, 0x2000 * MOST as u64 + 0x1000, RW));
    assert!(!s.add(0x5000, 0x5000, RW), "an empty span is never added");
}
