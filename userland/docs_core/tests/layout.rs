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

//! Line layout with a fixed cell width of one unit per character.

use nonos_docs_core::{parse_inline, wrap, Line, Style};

fn cells(s: &str, _: Style) -> u32 {
    s.chars().count() as u32
}

fn texts(lines: &[Line]) -> Vec<String> {
    lines.iter().map(|l| l.runs.iter().map(|r| r.text.as_str()).collect()).collect()
}

#[test]
fn breaks_at_spaces() {
    let l = wrap(&parse_inline("one two three four"), 9, &cells);
    assert_eq!(texts(&l), ["one two", "three", "four"]);
    assert!(l.iter().all(|x| x.width <= 9));
}

#[test]
fn a_long_word_breaks_between_characters() {
    let l = wrap(&parse_inline("abcdefghij"), 4, &cells);
    assert_eq!(texts(&l), ["abcd", "efgh", "ij"]);
}

#[test]
fn styles_split_runs_and_keep_spaces() {
    let l = wrap(&parse_inline("run `make` **now**"), 80, &cells);
    assert_eq!(texts(&l), ["run make now"]);
    let r = &l[0].runs;
    assert!(r.iter().any(|x| x.text == "make" && x.style.code));
    assert!(r.iter().any(|x| x.text == "now" && x.style.strong));
    assert_eq!(r.last().unwrap().x, 9);
}

#[test]
fn links_are_numbered_in_order() {
    let l = wrap(&parse_inline("[a](x) and [b](y)"), 80, &cells);
    let links: Vec<_> = l[0].runs.iter().filter_map(|r| r.style.link).collect();
    assert_eq!(links, [0, 1]);
}

#[test]
fn no_space_inside_a_word_made_of_two_spans() {
    let l = wrap(&parse_inline("foo**bar**"), 80, &cells);
    assert_eq!(texts(&l), ["foobar"]);
}

#[test]
fn empty_input_is_one_empty_line() {
    assert_eq!(wrap(&[], 10, &cells), vec![Line::default()]);
}
