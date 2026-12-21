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

//! The VT420 rectangle operations vttest draws with: fill (DECFRA), erase
//! (DECERA) and copy (DECCRA), held to the screen and, in origin mode,
//! counted from the scroll region.

#[path = "support/term.rs"]
mod support;
use support::term;

const ROWS: &str = "abcdef\r\nghijkl\r\nmnopqr";

#[test]
fn a_fill_writes_the_character_over_the_rectangle_only() {
    let t = term(6, 3, &format!("{ROWS}\x1b[35;1;2;2;4$x"));
    assert_eq!(t.row_text(0), "a###ef");
    assert_eq!(t.row_text(1), "g###kl");
    assert_eq!(t.row_text(2), "mnopqr");
}

#[test]
fn an_erase_blanks_the_rectangle_only() {
    let t = term(6, 3, &format!("{ROWS}\x1b[2;2;3;3$z"));
    assert_eq!(t.row_text(0), "abcdef");
    assert_eq!(t.row_text(1), "g  jkl");
    assert_eq!(t.row_text(2), "m  pqr");
}

#[test]
fn a_copy_moves_the_cells_and_clips_at_the_edge() {
    let t = term(6, 3, &format!("{ROWS}\x1b[1;1;2;2;1;2;5;1$v"));
    assert_eq!(t.row_text(1), "ghijab");
    assert_eq!(t.row_text(2), "mnopgh");
    let t = term(6, 3, &format!("{ROWS}\x1b[1;1;1;3;1;1;5;1$v"));
    assert_eq!(t.row_text(0), "abcdab", "what lands past the edge is dropped");
}

#[test]
fn crossed_corners_and_unprintable_fills_change_nothing() {
    for seq in ["\x1b[3;3;1;1$z", "\x1b[7;1;1;3;6$x", "\x1b[35;3;1;1;6$x"] {
        let t = term(6, 3, &format!("{ROWS}{seq}"));
        assert_eq!(t.row_text(0), "abcdef", "{seq:?}");
        assert_eq!(t.row_text(2), "mnopqr", "{seq:?}");
    }
}

#[test]
fn origin_mode_counts_rows_from_the_region() {
    let t = term(6, 3, &format!("{ROWS}\x1b[2;3r\x1b[?6h\x1b[1;1;1;6$z"));
    assert_eq!(t.row_text(0), "abcdef");
    assert_eq!(t.row_text(1), "");
    assert_eq!(t.row_text(2), "mnopqr");
}
