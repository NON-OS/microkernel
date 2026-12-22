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
//! Bounds the other tests leave: a region of one line is no region and an
//! accepted one homes the cursor to its top in origin mode, the scrollback
//! keeps its limit to the line, a reader of history keeps the same lines as
//! output arrives, the alternate screen shrinks around the cursor, a row
//! past the screen reads as its last, and search reaches the last line.

#[path = "support/term.rs"]
mod support;
use nonos_vt::{Pos, Term};
use support::term;

#[test]
fn a_region_of_one_line_is_ignored_and_origin_mode_homes_to_the_top() {
    let one = term(4, 4, "\x1b[3;3H\x1b[2;2r");
    assert_eq!((one.cursor().x, one.cursor().y), (2, 2), "an impossible region moves nothing");
    let origin = term(4, 4, "\x1b[?6h\x1b[2;3r");
    assert_eq!(origin.cursor().y, 1, "origin mode homes to the region's top");
}

#[test]
fn the_scrollback_keeps_its_limit_to_the_line() {
    let mut t = Term::new(4, 2, 3);
    t.feed(b"1\r\n2\r\n3\r\n4\r\n5\r\n6\r\n7");
    assert_eq!(t.history_len(), 3);
}

#[test]
fn a_reader_of_history_keeps_the_same_lines_as_output_arrives() {
    let mut t = term(4, 2, "1\r\n2\r\n3\r\n4\r\n5");
    t.scroll_view(1);
    let (top, offset) = (t.row_text(0), t.view_offset());
    t.feed(b"\r\n6");
    assert_eq!(t.row_text(0), top, "the line read stays");
    assert_eq!(t.view_offset(), offset + 1, "the view moves back by the line that came");
}

#[test]
fn the_alternate_screen_shrinks_around_the_cursor() {
    let mut t = term(4, 4, "\x1b[?1049h\x1b[4;1Hz");
    t.resize(4, 2);
    assert_eq!((t.cursor().y, t.row_text(1)), (1, "z".into()), "the cursor's row stays on view");
    let mut t = term(4, 4, "\x1b[?1049h\x1b[1;4H");
    t.resize(2, 4);
    assert_eq!(t.cursor().x, 1, "the cursor keeps inside the narrower screen");
}

#[test]
fn a_row_past_the_screen_reads_as_its_last() {
    let t = term(4, 2, "ab\r\ncd");
    assert!(core::ptr::eq(t.visible_line(9), t.visible_line(1)));
}

#[test]
fn search_reaches_the_last_line() {
    let t = term(4, 2, "ab\r\ncd");
    let from = Pos { line: t.first_line(), col: 0 };
    let hit = t.find("cd", from, false, true).map(|(a, _)| a.line);
    assert_eq!(hit, Some(t.last_line()));
}
