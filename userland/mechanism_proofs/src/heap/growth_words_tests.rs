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
//! A program's own words for a refused block are said on the line after
//! the heap's numbers, with the block and the heap in KiB, and only when it
//! gave some: the refusal is still a null, so the program ends in its own
//! words, not in a wait.

use super::failed::{on_refused, WORDS_MAX};
use super::growth_tests::{heap, serial, take};
use crate::slice::bytes::said;

const MIB: usize = 1 << 20;

fn refused_lines(words: &'static [u8]) -> Vec<String> {
    on_refused(words);
    let h = heap(8 * MIB, 16 * MIB);
    let _ = said();
    assert!(take(h, 32 * MIB).is_null(), "a block past the cap is a null");
    let lines = said();
    on_refused(b"");
    lines
}

#[test]
fn the_program_words_follow_the_heap_line() {
    let _s = serial();
    let lines = refused_lines(b"[ACPI] out of memory: the service stops");
    let at = lines.iter().position(|l| l.starts_with("[HEAP] refused ")).expect("the numbers");
    assert_eq!(
        lines.get(at + 1).map(String::as_str),
        Some("[ACPI] out of memory: the service stops (32768 KiB asked of a 16384 KiB heap)\n"),
        "{lines:?}"
    );
}

#[test]
fn no_words_given_no_line_more() {
    let _s = serial();
    let lines = refused_lines(b"");
    assert_eq!(lines.iter().filter(|l| l.contains("[HEAP] refused ")).count(), 1, "{lines:?}");
    assert!(lines.iter().all(|l| l.starts_with("[HEAP]")), "{lines:?}");
}

#[test]
fn words_past_the_most_are_cut_and_the_line_still_ends() {
    let _s = serial();
    static LONG: [u8; 300] = [b'w'; 300];
    let lines = refused_lines(&LONG);
    let line = lines.iter().find(|l| l.starts_with('w')).expect("the words said");
    assert!(line.starts_with(&"w".repeat(WORDS_MAX)), "{line}");
    assert!(!line.starts_with(&"w".repeat(WORDS_MAX + 1)), "cut at {WORDS_MAX}");
    assert!(line.ends_with(" KiB heap)\n"), "{line}");
}
