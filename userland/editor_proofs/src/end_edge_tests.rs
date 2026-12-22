// NONOS Operating System (AGPL-3.0-or-later)
//! The end of the text and the byte 0x80: Right and Delete at the end do
//! nothing, a double-click at the end selects the last word, and a letter
//! whose UTF-8 ends in 0x80 is part of the word it sits in.

use crate::edit_tests::{doc, text};

#[test]
fn right_and_delete_at_the_end_do_nothing() {
    let mut s = doc("ab");
    s.caret = 2;
    s.caret_right();
    assert_eq!(s.caret, 2, "Right stays at the end");
    assert!(!s.delete_forward(), "Delete at the end edits nothing");
    assert!(!s.undo(), "and leaves nothing to undo");
    assert_eq!(text(&s), "ab");
}

#[test]
fn a_double_click_at_the_end_selects_the_last_word() {
    let mut s = doc("one two");
    s.caret = 7;
    s.select_word();
    assert_eq!((s.sel_anchor, s.caret), (Some(4), 7));
}

#[test]
fn a_letter_ending_in_0x80_is_part_of_its_word() {
    // "À" is C3 80 in UTF-8.
    let mut s = doc("x a\u{c0}b y");
    s.caret = 2;
    s.word_right();
    assert_eq!(s.caret, 6, "a word move crosses aÀb whole");
    s.caret = 3;
    s.select_word();
    assert_eq!((s.sel_anchor, s.caret), (Some(2), 6), "a double-click takes aÀb whole");
}
