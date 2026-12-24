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

//! `tool.linux.box` starts a box only for words that name one first: the
//! box gets them behind `linux`, and any other argv is refused before
//! anything is started (tool_capsules/box_words.rs).

use super::box_words::box_words;

fn words(raw: &[&[u8]]) -> Option<Vec<String>> {
    box_words(raw)
}

#[test]
fn a_box_word_first_starts_the_box_behind_linux() {
    let got = words(&[b"--box", b"strict", b"python3", b"-m", b"unittest"]).unwrap();
    assert_eq!(got, ["linux", "--box", "strict", "python3", "-m", "unittest"]);
    let allow = words(&[b"--box", b"allow:/tmp/run", b"python3"]).unwrap();
    assert_eq!(allow[2], "allow:/tmp/run");
}

#[test]
fn an_argv_that_names_no_box_is_refused() {
    assert_eq!(words(&[]), None, "no words");
    assert_eq!(words(&[b""]), None, "one empty word");
    assert_eq!(words(&[b"python3", b"--box", b"strict"]), None, "the box after the program");
    assert_eq!(words(&[b"--box"]), None, "no box word");
    assert_eq!(words(&[b"--box", b""]), None, "an empty box word");
    assert_eq!(words(&[b"--boxes", b"strict"]), None, "only the exact word");
    assert_eq!(words(&[b"--box", b"strict", b"\xff"]), None, "a word that is not text");
}
