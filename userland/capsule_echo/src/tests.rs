// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What echo writes, as libc-test reads it and as POSIX gives it.

use super::render;

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| s.to_string()).collect()
}

#[test]
fn hello_is_six_bytes() {
    assert_eq!(render(&words(&["hello"])), b"hello\n");
}

#[test]
fn words_are_joined_by_one_space() {
    assert_eq!(render(&words(&["a", "b c", ""])), b"a b c \n");
}

#[test]
fn no_words_is_a_newline() {
    assert_eq!(render(&[]), b"\n");
}

#[test]
fn a_leading_n_leaves_the_newline_out() {
    assert_eq!(render(&words(&["-n", "x"])), b"x");
    assert_eq!(render(&words(&["-n"])), b"");
}

#[test]
fn n_elsewhere_and_escapes_are_words() {
    assert_eq!(render(&words(&["x", "-n"])), b"x -n\n");
    assert_eq!(render(&words(&["a\\nb"])), b"a\\nb\n");
}
