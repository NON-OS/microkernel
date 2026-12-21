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

//! Doubled lines, as vttest draws its banner: ESC # 6 doubles a line's
//! width, ESC # 3 and # 4 make it the top and bottom of double height, and
//! ESC # 5 puts it back. A doubled line holds half the columns, and the
//! cursor and wrapping stop there.

#[path = "support/term.rs"]
mod support;
use nonos_vt::line::LineSize;
use support::term;

#[test]
fn each_escape_sets_the_line_it_is_on() {
    for (seq, size) in
        [("6", LineSize::Wide), ("3", LineSize::TallTop), ("4", LineSize::TallBottom)]
    {
        let t = term(10, 3, &format!("\x1b[2;1H\x1b#{seq}"));
        assert_eq!(t.visible_line(1).size, size, "ESC # {seq}");
        assert_eq!(t.visible_line(0).size, LineSize::Single);
        let t = term(10, 3, &format!("\x1b[2;1H\x1b#{seq}\x1b#5"));
        assert_eq!(t.visible_line(1).size, LineSize::Single, "ESC # 5 after # {seq}");
    }
}

#[test]
fn a_doubled_line_holds_half_the_columns_and_wraps_there() {
    let t = term(10, 3, "\x1b#6abcdefg");
    assert_eq!(t.row_text(0), "abcde");
    assert_eq!(t.row_text(1), "fg");
    let t = term(10, 3, "\x1b#6\x1b[1;9Hx");
    assert_eq!(t.visible_line(0).cell(4).ch, 'x', "a move past the half stops at it");
}

#[test]
fn doubling_a_line_brings_the_cursor_back_inside_it() {
    let t = term(10, 3, "\x1b[1;9H\x1b#6x");
    assert_eq!(t.visible_line(0).cell(4).ch, 'x');
}

#[test]
fn erasing_the_screen_puts_every_line_back_to_single() {
    let t = term(10, 3, "\x1b#6\x1b[2;1H\x1b#3\x1b[2J");
    for y in 0..3 {
        assert_eq!(t.visible_line(y).size, LineSize::Single, "row {y}");
    }
}

#[test]
fn a_doubled_line_keeps_its_size_as_the_screen_scrolls() {
    let t = term(10, 3, "\x1b[3;1H\x1b#6wide\n");
    assert_eq!(t.visible_line(1).size, LineSize::Wide);
    assert_eq!(t.visible_line(2).size, LineSize::Single);
}

#[test]
fn a_point_on_a_doubled_line_names_the_character_under_it() {
    let (adv, cols) = (8, 10);
    assert_eq!(LineSize::Single.column_at(17, adv, cols), 2);
    for size in [LineSize::Wide, LineSize::TallTop, LineSize::TallBottom] {
        assert_eq!(size.column_at(0, adv, cols), 0, "{size:?}");
        assert_eq!(size.column_at(15, adv, cols), 0, "{size:?}: the second half of a pair");
        assert_eq!(size.column_at(16, adv, cols), 1, "{size:?}");
        assert_eq!(size.column_at(900, adv, cols), 4, "{size:?}: past the half it holds");
    }
}
