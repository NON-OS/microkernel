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

//! A notice's words as the panel shows them (state/toast/clean.rs): any app
//! may send one, so control and direction characters are spaces, a byte that
//! is no letter is left out, and a text the box cannot hold is cut at a word,
//! or a letter, with an ellipsis. Whatever comes, what is kept is UTF-8, fits
//! the box, and reads the same made fit again.

use crate::toast_state::toast::{Toast, UptimeMs, TOAST_TEXT_MAX};
use crate::toast_state::NotifyLevel;

fn shown(text: &[u8]) -> String {
    let t = Toast::new(text, NotifyLevel::Info, UptimeMs(0), 0);
    String::from_utf8(t.text[..t.len].to_vec()).expect("what is kept is UTF-8")
}

#[test]
fn control_and_direction_characters_are_spaces_and_runs_of_them_one() {
    assert_eq!(shown(b"Disk\n\n\tfull\x1b[31m now\x00\x7f"), "Disk full [31m now");
    assert_eq!(shown("a\u{202E}gnirts\u{2066}b\u{200B}c\u{FEFF}".as_bytes()), "a gnirts b c");
    assert_eq!(shown(b"  \t padded \r\n "), "padded");
    assert_eq!(shown(b"\x01\x02\x03"), "", "nothing to show is nothing");
}

#[test]
fn a_byte_that_is_no_letter_is_left_out_not_the_rest() {
    assert_eq!(shown(b"Battery \xFF\xFElow"), "Battery low");
    assert_eq!(shown(b"caf\xC3\xA9 \xC3"), "caf\u{e9}", "a letter cut short at the end goes");
}

#[test]
fn a_text_too_long_is_cut_at_a_word_with_an_ellipsis() {
    let long = "Files: the copy of the holiday pictures stopped because the disk is full";
    let s = shown(long.as_bytes());
    assert!(s.ends_with('\u{2026}'), "{s}");
    assert!(s.len() <= TOAST_TEXT_MAX, "{s}");
    let words = s.trim_end_matches('\u{2026}');
    assert!(long.starts_with(words) && long[words.len()..].starts_with(' '), "cut at a word: {s}");
    let exact = "x".repeat(TOAST_TEXT_MAX);
    assert_eq!(shown(exact.as_bytes()), exact, "a text that fits is not cut");
}

#[test]
fn a_huge_word_is_cut_at_a_letter_never_inside_one() {
    let word = "\u{e9}".repeat(TOAST_TEXT_MAX);
    let s = shown(word.as_bytes());
    assert!(s.len() <= TOAST_TEXT_MAX && s.ends_with('\u{2026}'), "{s}");
    assert!(s.trim_end_matches('\u{2026}').chars().all(|c| c == '\u{e9}'));
}

#[test]
fn whatever_comes_is_kept_whole_and_fit() {
    // Every byte value, in runs of every length, and texts of letters of
    // every width: each kept text is UTF-8 (shown() checks), fits the box,
    // and reads the same made fit again.
    let mut texts: Vec<Vec<u8>> = (0..=255u8).map(|b| vec![b; 70]).collect();
    texts.extend((1..90).map(|n| "a\u{e9}\u{4e2d}\u{1F600} ".repeat(n).into_bytes()));
    texts.extend((0..200u32).map(|i| (0..i % 97).map(|j| (i * 31 + j * 7) as u8).collect()));
    for text in &texts {
        let once = shown(text);
        assert!(once.len() <= TOAST_TEXT_MAX, "{once:?}");
        assert_eq!(shown(once.as_bytes()), once, "made fit twice: {text:?}");
        assert!(!once.chars().any(char::is_control), "{once:?}");
    }
}
