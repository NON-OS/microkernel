// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A word of blanks at a line end, a triple click on a continued line, and
//! a resize with the cursor on the second half of a wide character.

#[path = "support/term.rs"]
mod support;

use nonos_vt::term::Pos;
use support::term;

fn p(line: u64, col: usize) -> Pos {
    Pos { line, col }
}

#[test]
fn a_run_of_blanks_ends_at_the_last_column() {
    let t = term(6, 2, "ab");
    assert_eq!(t.word_at(p(0, 4)), (p(0, 2), p(0, 5)));
}

#[test]
fn a_triple_click_on_a_continued_line_takes_its_start() {
    let t = term(4, 3, "abcdefgh");
    assert_eq!(t.line_bounds(p(1, 1)), (p(0, 0), p(1, 3)));
}

#[test]
fn a_resize_keeps_the_cursor_on_a_wide_tail() {
    let mut t = term(10, 3, "a\u{6f22}\x1b[1;3H");
    assert_eq!(t.cursor().x, 2);
    t.resize(8, 3);
    assert_eq!((t.cursor().x, t.cursor().y), (2, 0));
}
