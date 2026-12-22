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

//! The shared bidi of the toolkit over plain lines of words: a
//! left-to-right line is left as it is; right-to-left words inside it are
//! shown in reverse order among themselves, in place; a right-to-left
//! paragraph runs from the right; a number inside a right-to-left run
//! keeps its own order; brackets in a right-to-left word are mirrored;
//! and every line shows each of its words exactly once.

use nonos_toolkit::text::bidi::{class, levels, needs_bidi, shown, visual, Class, Placed};

/// The words in shown order, each as drawn.
fn drawn(line: &str, rtl: bool) -> Vec<String> {
    let words: Vec<&str> = line.split(' ').collect();
    visual(&words, rtl)
        .into_iter()
        .map(
            |Placed { index, reversed }| {
                if reversed {
                    shown(words[index])
                } else {
                    words[index].into()
                }
            },
        )
        .collect()
}

#[test]
fn a_left_to_right_line_is_left_as_it_is() {
    let line = ["open", "the", "file", "(draft)"];
    assert!(!needs_bidi(&line, false));
    assert_eq!(drawn("open the file (draft)", false), line);
}

#[test]
fn right_to_left_words_reverse_among_themselves_in_place() {
    // "hello", Hebrew "shalom olam", "world".
    let got = drawn("hello שלום עולם world", false);
    assert_eq!(got, ["hello", "םלוע", "םולש", "world"]);
}

#[test]
fn a_right_to_left_paragraph_runs_from_the_right() {
    assert!(needs_bidi(&["a"], true));
    let got = drawn("שלום עולם", true);
    assert_eq!(got, ["םלוע", "םולש"]);
}

#[test]
fn a_number_in_a_right_to_left_run_keeps_its_order() {
    let got = drawn("שלום 2026 עולם", true);
    assert_eq!(got, ["םלוע", "2026", "םולש"], "the number is not reversed");
}

#[test]
fn brackets_in_a_right_to_left_word_are_mirrored() {
    assert_eq!(shown("(שלום)"), "(םולש)");
}

#[test]
fn every_word_is_shown_exactly_once() {
    let pool = ["a", "שלום", "42", "-", "עולם", "b(c)", "ك", ""];
    let mut seed = 0x9E37_79B9u32;
    for _ in 0..2000 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let n = (seed % 9) as usize;
        let words: Vec<&str> = (0..n).map(|i| pool[(seed as usize >> i) % pool.len()]).collect();
        for rtl in [false, true] {
            let mut seen: Vec<usize> = visual(&words, rtl).iter().map(|p| p.index).collect();
            seen.sort_unstable();
            assert_eq!(seen, (0..n).collect::<Vec<_>>(), "{words:?} rtl={rtl}");
        }
    }
}

#[test]
fn a_word_of_no_letter_and_no_digit_is_neutral() {
    assert_eq!(class(","), Class::N);
    assert_eq!(class("--"), Class::N);
    assert_eq!(class("(1)"), Class::Num);
}

#[test]
fn a_number_takes_the_direction_of_the_strong_word_before_it() {
    use Class::{Num, L, N, R};
    assert_eq!(levels(&[Num], false), [0], "alone in a left-to-right line");
    assert_eq!(levels(&[R, Num], false), [1, 2], "after Hebrew: in its run");
    assert_eq!(levels(&[R, N, Num], false), [1, 1, 2], "past a space too");
    assert_eq!(levels(&[R, L, Num], false), [1, 0, 0], "after Latin: left to right");
}

#[test]
fn a_neutral_between_two_right_to_left_words_joins_them() {
    use Class::{L, N, R};
    assert_eq!(levels(&[R, N, R], false), [1, 1, 1]);
    assert_eq!(levels(&[R, N, L], false), [1, 0, 0], "sides that differ: the paragraph's");
    assert_eq!(levels(&[L, N, L], true), [2, 2, 2]);
}
