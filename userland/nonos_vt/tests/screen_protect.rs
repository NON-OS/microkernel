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
//! DECSCA and the selective erases: what is written protected outlives
//! DECSED and DECSEL over every span they take, SGR 0 keeps the pen
//! protecting and a soft reset ends it, the plain ED and EL erase protected
//! cells as any other, and a protected wide character stays whole.

#[path = "support/term.rs"]
mod support;
use support::term;

/// "AB" protected, then "CD" not, on each of three rows, the cursor left
/// at the middle of the middle row.
const ROWS: &str =
    "\x1b[1\"qAB\x1b[0\"qCD\r\n\x1b[1\"qAB\x1b[0\"qCD\r\n\x1b[1\"qAB\x1b[0\"qCD\x1b[2;3H";

#[test]
fn decsel_keeps_the_protected_cells_over_each_span() {
    for (at, mode, want) in [(4, "", "ABC"), (3, "1", "AB D"), (3, "2", "AB")] {
        let t = term(4, 3, &format!("{ROWS}\x1b[2;{at}H\x1b[?{mode}K"));
        assert_eq!(t.row_text(1), want, "DECSEL {mode}");
        assert_eq!(t.row_text(0), "ABCD", "the other rows are untouched");
    }
}

#[test]
fn decsed_keeps_the_protected_cells_over_each_span() {
    let below = term(4, 3, &format!("{ROWS}\x1b[?J"));
    assert_eq!([below.row_text(0), below.row_text(1), below.row_text(2)], ["ABCD", "AB", "AB"]);
    let above = term(4, 3, &format!("{ROWS}\x1b[?1J"));
    assert_eq!([above.row_text(0), above.row_text(1), above.row_text(2)], ["AB", "AB D", "ABCD"]);
    let all = term(4, 3, &format!("{ROWS}\x1b[?2J"));
    assert_eq!([all.row_text(0), all.row_text(1), all.row_text(2)], ["AB", "AB", "AB"]);
}

#[test]
fn the_plain_erases_take_protected_cells_too() {
    assert_eq!(term(4, 3, &format!("{ROWS}\x1b[2K")).row_text(1), "");
    assert_eq!(term(4, 3, &format!("{ROWS}\x1b[2J")).row_text(0), "");
}

#[test]
fn sgr_0_keeps_the_pen_protecting_and_a_soft_reset_ends_it() {
    assert_eq!(term(4, 1, "\x1b[1\"q\x1b[1m\x1b[0mAB\x1b[?2K").row_text(0), "AB");
    assert_eq!(term(4, 1, "\x1b[1\"q\x1b[1m\x1b[mAB\x1b[?2K").row_text(0), "AB", "bare SGR");
    assert_eq!(term(4, 1, "\x1b[1\"q\x1b[!pAB\x1b[?2K").row_text(0), "");
    assert_eq!(term(4, 1, "\x1b[1\"q\x1b[2\"qAB\x1b[?2K").row_text(0), "");
}

#[test]
fn a_protected_wide_character_stays_whole_at_an_edge() {
    let t = term(5, 1, "a\x1b[1\"q\u{4e2d}\x1b[0\"qbc\x1b[1;3H\x1b[?1K");
    assert_eq!(t.row_text(0), term(5, 1, " \u{4e2d}bc").row_text(0));
}
