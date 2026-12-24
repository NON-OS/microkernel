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

//! A disk pulled mid-write is said once, in words, and so is its return;
//! nothing else is said, and an error that is not "no disk" changes nothing.

use super::rule::{line, Outcome, BACK, GONE};

#[test]
fn a_disk_that_stops_answering_is_said_once_and_its_return_once() {
    let mut gone = false;
    let mut said = Vec::new();
    for outcome in [
        Outcome::Answered,
        Outcome::NoDisk,
        Outcome::NoDisk,
        Outcome::Other,
        Outcome::NoDisk,
        Outcome::Answered,
        Outcome::Answered,
        Outcome::Other,
    ] {
        let (now, text) = line(gone, outcome);
        gone = now;
        said.extend(text);
    }
    assert_eq!(said, [GONE, BACK]);
    assert!(!gone);
}

#[test]
fn every_state_and_outcome() {
    use Outcome::*;
    assert_eq!(line(false, Answered), (false, None));
    assert_eq!(line(false, Other), (false, None));
    assert_eq!(line(false, NoDisk), (true, Some(GONE)));
    assert_eq!(line(true, NoDisk), (true, None));
    assert_eq!(line(true, Other), (true, None));
    assert_eq!(line(true, Answered), (false, Some(BACK)));
}

#[test]
fn the_words_say_what_a_person_needs() {
    assert!(GONE.starts_with("[BLOCK] "));
    assert!(GONE.contains("removed"));
    assert!(GONE.contains("may not be there"));
    assert!(BACK.starts_with("[BLOCK] ") && BACK.contains("answers again"));
    assert!(GONE.is_ascii() && BACK.is_ascii());
}
