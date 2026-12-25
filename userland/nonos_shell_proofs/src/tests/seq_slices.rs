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

//! `seq` written a slice at a time, as the Terminal writes it so that a
//! long one leaves the screen and Ctrl+C their turn, prints what it prints
//! whole, and stops where it stops.

use nonos_shell::builtin::seq::{plan, run, Step};

use crate::kit::{argv, Lines};

fn whole(line: &str) -> (Vec<String>, bool) {
    let mut out = Lines(Vec::new());
    let ok = run(&mut out, &argv(line));
    (out.text(), ok)
}

fn sliced(line: &str, rows: usize) -> (Vec<String>, bool, usize) {
    let mut out = Lines(Vec::new());
    let mut seq = plan(&argv(line)).expect("a sequence");
    let mut slices = 0;
    loop {
        slices += 1;
        if let Step::Done(ok) = seq.emit(&mut out, rows) {
            return (out.text(), ok, slices);
        }
    }
}

#[test]
fn a_sequence_in_slices_is_the_sequence_whole() {
    for line in ["seq 10", "seq 3 7", "seq 10 -3 -5", "seq 5 1", "seq -2 2"] {
        let (all, ok) = whole(line);
        for rows in [1, 2, 3, 7, 64] {
            let (parts, done, _) = sliced(line, rows);
            assert_eq!((&parts, done), (&all, ok), "{line} in slices of {rows}");
        }
    }
    let (rows, _) = whole("seq 3");
    assert_eq!(rows, ["1", "2", "3"]);
}

#[test]
fn each_slice_writes_no_more_than_it_was_given() {
    let mut out = Lines(Vec::new());
    let mut seq = plan(&argv("seq 1000")).expect("a sequence");
    assert_eq!(seq.emit(&mut out, 300), Step::More);
    assert_eq!(out.0.len(), 300);
    assert_eq!(seq.emit(&mut out, 300), Step::More);
    assert_eq!(out.text()[599], "600");
    let (_, ok, slices) = sliced("seq 1000", 300);
    assert!(ok && slices == 4, "{slices} slices");
}

#[test]
fn the_bound_and_the_end_of_numbers_hold_across_slices() {
    let (rows, ok, _) = sliced("seq 100005", 4096);
    assert!(!ok && rows.len() == 100_001, "{} rows", rows.len());
    assert_eq!(rows.last().map(String::as_str), Some("seq: stopped at 100000 lines"));
    let top = i64::MAX;
    let (rows, ok, _) = sliced(&format!("seq {} 1 {top}", top - 1), 1);
    assert!(ok && rows.len() == 2, "{rows:?}");
}

#[test]
fn a_sequence_that_cannot_be_says_why() {
    assert!(plan(&argv("seq")).is_err());
    assert!(plan(&argv("seq a")).is_err());
    assert!(plan(&argv("seq 1 0 5")).is_err());
    assert_eq!(whole("seq 1 0 5").0, ["seq: step may not be zero"]);
}
