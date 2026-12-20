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

//! The emoji form a variation selector asks for, under ?2027 and without it.

#[path = "support/term.rs"]
mod support;
use support::term;

const HEART: &str = "\u{2764}\u{fe0f}";

#[test]
fn without_the_mode_a_selected_emoji_keeps_one_cell_as_xterm_does() {
    let t = term(6, 1, &format!("{HEART}!"));
    assert_eq!(t.visible_line(0).cell(1).ch, '!');
}

#[test]
fn with_the_mode_a_selected_emoji_takes_two_cells() {
    let t = term(6, 1, &format!("\x1b[?2027h{HEART}!"));
    let line = t.visible_line(0);
    assert!(line.cell(0).is_wide());
    assert!(line.cell(1).is_tail());
    assert_eq!(line.cell(2).ch, '!');
    assert_eq!(t.row_text(0), format!("{HEART}!"));
}

#[test]
fn widening_keeps_the_colour_it_was_drawn_in() {
    let t = term(6, 1, "\x1b[?2027h\x1b[31m\u{2764}\x1b[32m\u{fe0f}");
    let line = t.visible_line(0);
    assert_eq!(line.cell(0).fg, line.cell(1).fg);
    assert_ne!(line.cell(0).fg, t.visible_line(0).cell(3).fg);
}

#[test]
fn at_the_last_column_it_wraps_whole() {
    let t = term(4, 2, &format!("\x1b[?2027habc{HEART}"));
    assert_eq!(t.row_text(0), "abc");
    assert!(t.visible_line(1).cell(0).is_wide());
    assert_eq!((t.cursor().x, t.cursor().y), (2, 1));
}

#[test]
fn at_the_last_column_without_wrap_it_stays_narrow() {
    let t = term(4, 1, &format!("\x1b[?2027h\x1b[?7labc{HEART}"));
    assert_eq!(t.row_text(0), format!("abc{HEART}"));
    assert!(!t.visible_line(0).cell(3).is_wide());
}

#[test]
fn in_insert_mode_it_pushes_the_rest_one_more_cell() {
    let t = term(6, 1, &format!("xyz\x1b[1G\x1b[?2027h\x1b[4h{HEART}"));
    assert_eq!(t.row_text(0), format!("{HEART}xyz"));
    assert_eq!(t.visible_line(0).cell(2).ch, 'x');
}

#[test]
fn an_emoji_already_wide_is_not_widened_again() {
    let t = term(6, 1, "\x1b[?2027h😀\u{fe0f}!");
    assert_eq!(t.visible_line(0).cell(2).ch, '!');
}

#[test]
fn the_mode_answers_decrqm() {
    let mut t = term(8, 1, "\x1b[?2027$p\x1b[?2027h\x1b[?2027$p");
    let r = String::from_utf8(t.take_replies()).unwrap();
    assert_eq!(r, "\x1b[?2027;2$y\x1b[?2027;1$y");
}
