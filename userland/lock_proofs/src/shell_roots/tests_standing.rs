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

//! The boot as the shell holds it: nothing written before the keyring is
//! settled or after a list was held back, a generation counted only once
//! it is on the disk, and a failure said once.

use nonos_lock::wire::{E_ACCES, E_INVAL, E_NOENT, OK};

use super::keep::Fail;
use super::seen::Seen;
use super::standing::{Boot, Roots};

fn handed() -> Roots {
    let mut roots = Roots::default();
    roots.handing(Seen::Nothing);
    roots.answered(OK);
    roots
}

#[test]
fn nothing_is_written_before_the_hand_over_or_after_a_list_was_held_back() {
    let mut roots = Roots::default();
    assert_eq!(roots.boot(), Boot::Waiting);
    assert!(!roots.offered(1, &[1; 1021]), "written while the keyring still waits");
    roots.withhold();
    assert_eq!(roots.boot(), Boot::Withheld);
    assert!(!roots.offered(1, &[1; 1021]), "a record held back was written over");
}

#[test]
fn each_answer_to_the_hand_over_settles_the_boot() {
    for status in [OK, E_ACCES] {
        let mut roots = Roots::default();
        roots.handing(Seen::Nothing);
        roots.answered(status);
        assert_eq!(roots.boot(), Boot::Handed, "status {status}");
    }
    for status in [E_INVAL, E_NOENT, -1, 7] {
        let mut roots = Roots::default();
        roots.handing(Seen::Nothing);
        roots.answered(status);
        assert_eq!(roots.boot(), Boot::Withheld, "status {status}");
    }
    // An answer to nothing this shell handed settles nothing to write on.
    let mut roots = Roots::default();
    roots.answered(OK);
    assert_eq!(roots.boot(), Boot::Withheld);
}

#[test]
fn a_generation_counts_as_written_only_once_it_is_kept() {
    let mut roots = handed();
    assert_eq!(roots.written(), 0);
    assert!(roots.offered(3, &[1; 1021]));
    assert!(!roots.offered(3, &[]), "no bytes is nothing newer");
    assert!(roots.failed(3, Fail::Persist));
    assert_eq!(roots.written(), 0, "a failed persist counted as written");
    assert!(roots.offered(3, &[1; 1021]), "a failed write is not tried again");
    roots.kept(3);
    assert_eq!(roots.written(), 3);
    assert!(!roots.offered(3, &[1; 1021]), "the same generation written twice");
    assert!(roots.offered(2, &[1; 1021]), "any other generation is written as offered");
}

#[test]
fn a_failure_is_said_once_and_again_when_it_changes() {
    let mut roots = handed();
    assert!(roots.failed(3, Fail::Write));
    assert!(!roots.failed(3, Fail::Write), "said every round");
    assert!(roots.failed(3, Fail::Persist), "another failure of the same list");
    assert!(roots.failed(4, Fail::Persist), "the same failure of a newer list");
    roots.kept(4);
    assert!(roots.failed(5, Fail::Persist), "a failure after a write that worked");
}

#[test]
fn an_answer_that_does_not_read_is_said_once() {
    let mut roots = handed();
    assert!(roots.unread());
    assert!(!roots.unread(), "said every round");
}
