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

//! A file another app holds open: the vfs answers EBUSY for a rename, a
//! delete or a move of it, and Files says who holds it and what to do.

use files_screen_proofs::fm::full_words::{said, Refusals, IN_USE, SOME_IN_USE};
use nonos_app_skeleton::clients::vfs::{errmsg, BUSY};

#[test]
fn a_file_held_open_says_another_app_has_it_and_what_to_do() {
    assert_eq!(errmsg(-16), BUSY);
    assert_eq!(said(errmsg(-16)), IN_USE);
    for words in [IN_USE, SOME_IN_USE] {
        let text = core::str::from_utf8(words).unwrap();
        assert!(text.contains("another app") || text.contains("Another app"), "{text}");
        assert!(text.ends_with("then try again"), "{text}");
    }
}

#[test]
fn a_run_of_writes_names_the_file_held_open() {
    let mut all = Refusals::default();
    all.note(Err(BUSY));
    assert_eq!(all.words(b"done", b"some", b"none"), IN_USE);
    assert_eq!(all.why("other"), BUSY);
    let mut part = Refusals::default();
    part.note(Ok(()));
    part.note(Err(BUSY));
    assert_eq!(part.words(b"done", b"some", b"none"), SOME_IN_USE);
    let mut other = Refusals::default();
    other.note(Err("not found"));
    assert_eq!(other.words(b"done", b"some", b"none"), b"none");
}
