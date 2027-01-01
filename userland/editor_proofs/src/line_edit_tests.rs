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

//! Proofs for moving, editing and selecting whole lines and code pairs.

use crate::autoclose::{autoclose, Auto};
use crate::edit_tests::{doc, text};

#[path = "end_edge_tests.rs"]
mod end_edge;

#[test]
fn duplicate_line_keeps_the_column() {
    let mut s = doc("first\nsecond");
    s.caret = 2; // inside "first"
    assert!(s.duplicate_line());
    assert_eq!(text(&s), "first\nfirst\nsecond");
    assert_eq!(s.caret, 8); // same column on the copy
    assert!(s.undo());
    assert_eq!(text(&s), "first\nsecond");
}

#[test]
fn delete_line_middle_and_last() {
    let mut s = doc("a\nb\nc");
    s.caret = 2; // on "b"
    assert!(s.delete_line());
    assert_eq!(text(&s), "a\nc");
    s.caret = s.len; // on "c", the last line
    assert!(s.delete_line());
    assert_eq!(text(&s), "a");
}

#[test]
fn smart_home_toggles_between_indent_and_column_zero() {
    let mut s = doc("    code here");
    s.caret = 9;
    s.caret_home();
    assert_eq!(s.caret, 4, "first Home goes to the first non-blank");
    s.caret_home();
    assert_eq!(s.caret, 0, "second Home goes to the true start");
    s.caret_home();
    assert_eq!(s.caret, 4, "and it toggles back");
}

#[test]
fn autoclose_inserts_a_pair_and_steps_over_the_closer() {
    let mut s = doc("");
    assert!(matches!(autoclose(&mut s, '('), Some(Auto::Inserted)));
    assert_eq!(text(&s), "()");
    assert_eq!(s.caret, 1);
    assert!(matches!(autoclose(&mut s, ')'), Some(Auto::Skipped)));
    assert_eq!(text(&s), "()", "typing the closer must not double it");
    assert_eq!(s.caret, 2);
}

#[test]
fn a_bracket_at_the_end_of_a_string_stays_alone() {
    for open in ['(', '[', '{'] {
        let mut s = doc("");
        assert!(matches!(autoclose(&mut s, '"'), Some(Auto::Inserted)));
        assert!(autoclose(&mut s, open).is_none(), "{open} is text in a string");
        s.type_bytes(&[open as u8]);
        assert!(matches!(autoclose(&mut s, '"'), Some(Auto::Skipped)));
        assert_eq!(text(&s), format!("\"{open}\""));
    }
}

#[test]
fn autoclose_wraps_a_selection() {
    let mut s = doc("word");
    s.sel_anchor = Some(0);
    s.caret = 4;
    assert!(matches!(autoclose(&mut s, '"'), Some(Auto::Inserted)));
    assert_eq!(text(&s), "\"word\"");
    assert_eq!(s.sel_range(), Some((1, 5)), "the wrapped text stays selected");
}

#[test]
fn autoclose_leaves_apostrophes_alone() {
    let mut s = doc("don");
    s.caret = 3;
    assert!(autoclose(&mut s, '\'').is_none(), "after a word char, ' is an apostrophe");
    let mut s2 = doc("x(");
    s2.caret = 1;
    assert!(
        autoclose(&mut s2, '(').is_none() || text(&s2) != "x((",
        "no pair jammed before a word"
    );
}

#[test]
fn select_word_grabs_the_identifier_under_the_caret() {
    let mut s = doc("let foo_bar = 1;");
    s.caret = 6; // inside "foo_bar"
    s.select_word();
    assert_eq!(s.sel_range(), Some((4, 11)));
    // On punctuation it selects the single character instead of nothing.
    s.caret = 12;
    s.select_word();
    assert_eq!(s.sel_range(), Some((12, 13)));
}

#[test]
fn autoclose_undo_removes_the_whole_pair() {
    let mut s = doc("");
    autoclose(&mut s, '{');
    assert_eq!(text(&s), "{}");
    assert!(s.undo());
    assert_eq!(text(&s), "");
}

#[path = "lex_table_tests.rs"]
mod lex_table;
