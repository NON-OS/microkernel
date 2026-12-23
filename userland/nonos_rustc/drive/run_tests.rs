// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::{last, tail};

#[test]
fn the_last_lines_are_kept_in_order_and_blank_ones_dropped() {
    let log = b"a\n\nb\n  \nc\nd\n";
    assert_eq!(last(log, 3, 80), "b | c | d");
    assert_eq!(tail(log), "b | c | d");
    assert_eq!(last(log, 10, 80), "a | b | c | d");
    assert_eq!(last(b"", 3, 80), "");
}

#[test]
fn a_line_past_the_width_is_cut_at_a_character() {
    assert_eq!(last("ab\u{e9}de\n".as_bytes(), 1, 3), "ab\u{e9}...");
    assert_eq!(last(b"abc\n", 1, 3), "abc");
}

#[test]
fn the_record_of_a_failed_link_holds_the_error_of_the_linker() {
    let command = format!("  = note: \"rust-lld\" {}", "\"x.rlib\" ".repeat(4000));
    let log = format!(
        "   Compiling serde_core\nerror: linking with `rust-lld` failed\n{command}\n  = note: \
         rust-lld: error: undefined hidden symbol: s\n          >>> referenced by fd.c\n\n\
         error: could not compile `serde_core` (build script) due to 1 previous error\n"
    );
    let got = last(log.as_bytes(), 32, 160);
    assert!(got.contains("rust-lld: error: undefined hidden symbol: s"));
    assert!(got.contains("error: linking with `rust-lld` failed"));
    assert!(got.len() < 32 * (160 * 4 + 6), "{}", got.len());
}

#[test]
fn the_record_is_bounded_however_long_the_log() {
    let log = format!("{}\n", "\u{1f600}".repeat(1000)).repeat(1000);
    let got = last(log.as_bytes(), 32, 160);
    assert_eq!(got.split(" | ").count(), 32);
    assert!(got.split(" | ").all(|l| l.chars().count() == 163));
}
