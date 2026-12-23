// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Find and replace visit matches that share a selection boundary.

use super::{doc, text};

#[test]
fn find_is_case_insensitive_and_wraps() {
    let mut s = doc("Alpha beta ALPHA gamma alpha");
    s.find_buf = String::from("alpha");
    assert_eq!(s.find_count(), 3);
    s.caret = 10;
    s.find_next(true);
    assert_eq!(s.sel_range(), Some((11, 16)));
    s.find_next(true);
    assert_eq!(s.sel_range(), Some((23, 28)));
    s.find_next(true); // wraps to the first match
    assert_eq!(s.sel_range(), Some((0, 5)));
}

#[test]
fn find_visits_adjacent_matches_before_wrapping() {
    let mut state = doc("ééé");
    state.find_buf = String::from("é");
    state.find_incremental();
    for span in [(0, 2), (2, 4), (4, 6), (0, 2)] {
        assert_eq!(state.sel_range(), Some(span));
        state.find_next(true);
    }
}

#[test]
fn replace_current_selects_the_match_after_a_deleted_match() {
    let mut state = doc("ababab");
    state.find_buf = String::from("ab");
    state.find_incremental();
    assert!(state.replace_current());
    assert_eq!(&state.buf[..state.len], b"abab");
    assert_eq!(state.sel_range(), Some((0, 2)));
}

#[test]
fn replace_all_deletes_every_adjacent_match() {
    let mut state = doc("ababab!");
    state.find_buf = String::from("ab");
    assert_eq!(state.replace_all(), 3);
    assert_eq!(&state.buf[..state.len], b"!");
}

#[test]
fn replace_current_rewrites_the_match_and_steps_on() {
    let mut s = doc("old code, old habits");
    s.find_buf = String::from("old");
    s.replace_buf = String::from("new");
    s.caret = 0;
    s.find_incremental(); // selects the first "old"
    assert!(s.replace_current());
    assert_eq!(text(&s), "new code, old habits");
    assert_eq!(s.sel_range(), Some((10, 13)), "the next match is selected");
}

#[test]
fn replace_all_counts_and_terminates_when_replacement_contains_query() {
    let mut s = doc("aaa");
    s.find_buf = String::from("a");
    s.replace_buf = String::from("aa");
    // Each original match is rewritten once, even when its replacement
    // contains the query.
    assert_eq!(s.replace_all(), 3);
    assert_eq!(text(&s), "aaaaaa");
}

#[test]
fn replace_all_simple_pass() {
    let mut s = doc("x = x + x;");
    s.find_buf = String::from("x");
    s.replace_buf = String::from("total");
    assert_eq!(s.replace_all(), 3);
    assert_eq!(text(&s), "total = total + total;");
}

#[path = "doc_scan_tests.rs"]
mod scan;
