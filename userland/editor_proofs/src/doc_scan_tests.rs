// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The line walk of the list commands, restyling a span of a block, and a
//! forward find that starts past the last place a match can begin.

use crate::doc::block::Block;
use crate::doc::kind::BlockKind;
use crate::doc::list::scan::{next_line, run_start};
use crate::doc::restyle::set_style;
use crate::doc::style::RunStyle;

#[test]
fn the_next_line_starts_past_the_newline() {
    let buf = b"ab\ncd\n";
    assert_eq!(next_line(buf, 0), Some(3));
    assert_eq!(next_line(buf, 3), Some(6));
    assert_eq!(next_line(b"ab", 0), None);
}

#[test]
fn a_numbered_run_starts_at_its_first_item() {
    let buf = b"intro\n1. a\n2. b\n3. c";
    assert_eq!(run_start(buf, 16), 6, "from the third item");
    assert_eq!(run_start(buf, 6), 6, "from the first");
    assert_eq!(run_start(b"1. a\n2. b", 5), 0, "a run at the top");
}

#[test]
fn restyling_splits_and_merges_runs() {
    let mut b = Block::plain(BlockKind::Paragraph, "hello world", RunStyle::body());
    set_style(&mut b, 0, 5, &|s| s.bold = true);
    let lens: Vec<(usize, bool)> = b.runs.iter().map(|r| (r.len, r.style.bold)).collect();
    assert_eq!(lens, [(5, true), (6, false)]);
    set_style(&mut b, 5, 6, &|s| s.bold = true);
    let lens: Vec<(usize, bool)> = b.runs.iter().map(|r| (r.len, r.style.bold)).collect();
    assert_eq!(lens, [(11, true)], "alike runs merge");
}

#[test]
fn find_from_the_end_wraps_to_the_last_start() {
    let mut s = crate::edit_tests::doc("xab");
    s.find_buf = String::from("b");
    s.caret = 3;
    s.find_next(true);
    assert_eq!(s.sel_range(), Some((2, 3)));
}
