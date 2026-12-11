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

//! Each reason a manifest is refused reads as its own sentence, so `nonos dev
//! grant` can tell the person what to change, and names the line it is on.

use nonos_dev::{parse, Why};

const ALL: [Why; 9] = [
    Why::TooLarge,
    Why::NotAField,
    Why::UnknownKey,
    Why::Twice,
    Why::BadName,
    Why::UnknownLanguage,
    Why::UnknownWords,
    Why::Repeated,
    Why::Missing,
];

#[test]
fn every_reason_says_something_of_its_own() {
    for (i, a) in ALL.iter().enumerate() {
        assert!(!a.says().is_empty(), "{a:?}");
        for b in &ALL[i + 1..] {
            assert_ne!(a.says(), b.says(), "{a:?} and {b:?}");
        }
    }
}

#[test]
fn a_refusal_names_its_line_and_its_reason() {
    let r = parse(b"name: notes\nlanguage: rust\nneeds: run\ncolour: blue\n").unwrap_err();
    assert_eq!((r.why, r.line), (Why::UnknownKey, 4));
    assert!(r.why.says().contains("may ask for"));
}
