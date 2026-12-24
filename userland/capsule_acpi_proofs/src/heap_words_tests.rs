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

//! The ACPI service's words for a heap that refused a block: one line of
//! its own, in words, short enough that the heap says them whole.

use crate::heap_words::WORDS;

/// The most of a program's words the heap says (libc heap/failed.rs).
const HEAP_WORDS_MAX: usize = 200;

#[test]
fn the_words_are_one_acpi_line_the_heap_says_whole() {
    assert!(WORDS.starts_with(b"[ACPI] out of memory: "), "{}", String::from_utf8_lossy(WORDS));
    assert!(WORDS.len() <= HEAP_WORDS_MAX, "{} bytes", WORDS.len());
    assert!(WORDS.iter().all(|b| b.is_ascii_graphic() || *b == b' '), "one line of text");
}

#[test]
fn the_words_say_what_stops_and_that_it_comes_back() {
    let w = String::from_utf8_lossy(WORDS);
    for said in ["stops", "battery", "lid", "button", "started again"] {
        assert!(w.contains(said), "{said}: {w}");
    }
    assert!(!w.contains("0x") && !w.contains("_kb"), "plain words, no numbers: {w}");
}
