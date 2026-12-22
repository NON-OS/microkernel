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
//! The edges the other screen tests leave: scrolling, inserting or deleting
//! at least a whole region blanks it whole, the cursor stops at the margin
//! it stands on, a tab from a tab stop goes on to the next, and the partial
//! erases keep, and take, the cell under the cursor as they should.

#[path = "support/term.rs"]
mod support;
use support::term;

const ROWS: &str = "a\r\nb\r\nc\r\nd";

fn rows(input: &str) -> [String; 4] {
    let t = term(4, 4, input);
    [0, 1, 2, 3].map(|y| t.row_text(y))
}

#[test]
fn scrolling_a_region_by_its_height_or_more_blanks_it_whole() {
    for n in [2, 5] {
        assert_eq!(rows(&format!("{ROWS}\x1b[2;3r\x1b[{n}S")), ["a", "", "", "d"], "SU {n}");
        assert_eq!(rows(&format!("{ROWS}\x1b[2;3r\x1b[{n}T")), ["a", "", "", "d"], "SD {n}");
    }
}

#[test]
fn inserting_or_deleting_past_the_region_blanks_to_its_foot() {
    for n in [3, 9] {
        assert_eq!(rows(&format!("{ROWS}\x1b[2;1H\x1b[{n}L")), ["a", "", "", ""], "IL {n}");
        assert_eq!(rows(&format!("{ROWS}\x1b[2;1H\x1b[{n}M")), ["a", "", "", ""], "DL {n}");
    }
}

#[test]
fn the_cursor_stops_at_the_margin_it_stands_on() {
    let up = term(4, 4, "\x1b[2;3r\x1b[2;1H\x1b[9A");
    assert_eq!(up.cursor().y, 1, "CUU from the top margin stays on it");
    let down = term(4, 4, "\x1b[2;3r\x1b[3;1H\x1b[9B");
    assert_eq!(down.cursor().y, 2, "CUD from the bottom margin stays on it");
}

#[test]
fn a_tab_from_a_tab_stop_goes_on_to_the_next() {
    let t = term(20, 1, "\x1b[1;9H\t");
    assert_eq!(t.cursor().x, 16);
}

#[test]
fn the_partial_erases_keep_and_take_the_cell_under_the_cursor() {
    let to_end = term(4, 2, "abcd\r\nefgh\x1b[1;3H\x1b[J");
    assert_eq!([to_end.row_text(0), to_end.row_text(1)], ["ab", ""], "ED 0 keeps what is before");
    let to_start = term(4, 2, "abcd\r\nefgh\x1b[2;2H\x1b[1J");
    assert_eq!(
        [to_start.row_text(0), to_start.row_text(1)],
        ["", "  gh"],
        "ED 1 takes the cursor's cell"
    );
}
