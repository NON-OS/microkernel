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

//! Proofs for the code-editing features layered on the edit path: word motion,
//! block indent, comment toggling, line duplication and deletion, smart Home,
//! and bracket auto-closing. Each one must also unwind through a single undo.

use crate::edit_tests::{doc, text};
use crate::state::State;

fn set_path(s: &mut State, path: &str) {
    s.path[..path.len()].copy_from_slice(path.as_bytes());
    s.path_len = path.len();
}

#[test]
fn word_motion_stops_at_class_boundaries() {
    let mut s = doc("let foo_bar = call(x);");
    s.caret = 0;
    s.word_right();
    assert_eq!(s.caret, 3); // after "let"
    s.word_right();
    assert_eq!(s.caret, 11); // after "foo_bar"
    s.caret = 11;
    s.word_left();
    assert_eq!(s.caret, 4); // back to the start of "foo_bar"
}

#[test]
fn delete_word_left_is_one_edit() {
    let mut s = doc("alpha beta");
    s.caret = 10;
    assert!(s.delete_word_left());
    assert_eq!(text(&s), "alpha ");
    assert!(s.undo());
    assert_eq!(text(&s), "alpha beta");
}

#[test]
fn indent_adds_four_spaces_per_selected_line() {
    let mut s = doc("one\ntwo\n\nthree");
    s.sel_anchor = Some(0);
    s.caret = s.len;
    assert!(s.indent_selection());
    assert_eq!(text(&s), "    one\n    two\n\n    three");
    assert!(s.undo());
    assert_eq!(text(&s), "one\ntwo\n\nthree");
}

#[test]
fn dedent_removes_spaces_or_a_tab() {
    let mut s = doc("    one\n\ttwo\nthree");
    s.sel_anchor = Some(0);
    s.caret = s.len;
    assert!(s.dedent_selection());
    assert_eq!(text(&s), "one\ntwo\nthree");
}

#[test]
fn text_typed_behind_a_dedent_keeps_the_indent_that_is_left() {
    let mut s = doc("if a:\n        ");
    s.caret = s.len;
    assert!(s.dedent_selection());
    assert!(s.type_bytes(b"b"));
    assert_eq!(text(&s), "if a:\n    b");
}

#[test]
fn a_dedent_keeps_the_caret_beside_its_letter() {
    let mut s = doc("        one");
    s.caret = 9;
    assert!(s.dedent_selection());
    assert_eq!((s.caret, s.sel_range()), (5, None));
    s.caret = 2;
    assert!(s.dedent_selection());
    assert_eq!((s.caret, text(&s)), (0, "one"));
}

#[test]
fn selection_is_multiline_gates_tab_behavior() {
    let mut s = doc("one\ntwo");
    s.sel_anchor = Some(0);
    s.caret = 2;
    assert!(!s.selection_is_multiline());
    s.caret = 6;
    assert!(s.selection_is_multiline());
}

#[test]
fn toggle_comment_adds_then_removes() {
    let mut s = doc("fn main() {}\nlet x = 1;");
    set_path(&mut s, "/main.rs");
    s.sel_anchor = Some(0);
    s.caret = s.len;
    assert!(s.toggle_comment());
    assert_eq!(text(&s), "// fn main() {}\n// let x = 1;");
    assert!(s.toggle_comment());
    assert_eq!(text(&s), "fn main() {}\nlet x = 1;");
}

#[test]
fn toggle_comment_uses_the_language_marker() {
    let mut s = doc("import os");
    set_path(&mut s, "/tool.py");
    s.caret = 0;
    assert!(s.toggle_comment());
    assert_eq!(text(&s), "# import os");
}

#[test]
fn toggle_comment_keeps_indentation() {
    let mut s = doc("    body();");
    set_path(&mut s, "/a.c");
    s.caret = 6;
    assert!(s.toggle_comment());
    assert_eq!(text(&s), "    // body();");
}

#[path = "line_edit_tests.rs"]
mod line_edit_tests;
