// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The generic lexer's comment openers, the stored form of a table row, and
//! a quote typed after a character whose last byte is 0x80.

use crate::autoclose::autoclose;
use crate::doc::table::syntax::{cell_span, col_count, col_of_offset, is_row};
use crate::edit_tests::{doc, text};
use crate::highlight::{classify, Tok};

fn comment(src: &[u8]) -> Vec<bool> {
    classify(src).iter().map(|t| *t == Tok::Comment).collect()
}

#[test]
fn a_lone_slash_or_hyphen_opens_no_comment() {
    assert!(!comment(b"a / b")[2]);
    assert!(!comment(b"a - b")[2]);
    assert!(comment(b"a -- b")[2]);
}

#[test]
fn a_block_comment_ends_at_its_close() {
    let c = comment(b"/* x */ y");
    assert!(c[..7].iter().all(|&b| b), "the comment and its close");
    assert!(!c[8], "the word after it");
    assert!(comment(b"/* x").iter().all(|&b| b), "an open comment runs to the end");
    assert!(comment(b"/* x*").iter().all(|&b| b), "a star at the end closes nothing");
}

#[test]
fn a_row_is_a_pipe_delimited_line() {
    assert!(is_row("|a|b|"));
    assert!(!is_row("|a|b"));
    assert_eq!(col_count("|a|b|"), 2);
    assert_eq!(cell_span("|ab|cd|", 1), Some((4, 6)));
    assert_eq!(col_of_offset("|a|b|", 99), 1, "past the end is the last column");
}

#[test]
fn a_quote_after_a_two_byte_letter_is_an_apostrophe() {
    /* U+0100 is C4 80: its last byte is the lowest a non-ASCII byte can be. */
    let mut s = doc("\u{100}");
    s.caret = 2;
    assert!(autoclose(&mut s, '\'').is_none());
    assert_eq!(text(&s), "\u{100}");
}
