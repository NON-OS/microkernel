// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `exec hwreport --print` from a Terminal that exports HOME: the argv
//! leads with a start header, which `nonos_libc::slice::bytes::args_into`
//! skips by `header_end`, so hwreport asks what it asked with none.

use crate::pure::args::{ask, Ask, Refused};

#[path = "../../libc/src/slice/start_header.rs"]
mod start_header;

const HEADER: &[u8] = b"\x01nonos-start/1\0env=HOME=/home/nonos\0\x01\0";

/// The words `args_into` hands hwreport for `blob`.
fn handed(blob: &[u8]) -> &[u8] {
    &blob[start_header::header_end(blob)..]
}

#[test]
fn a_header_before_the_words_asks_what_the_words_ask() {
    let cases: [(&[u8], Result<Ask, Refused>); 4] = [
        (b"hwreport\0--print", Ok(Ask::Print)),
        (b"hwreport", Ok(Ask::Save)),
        (b"hwreport\0--send", Ok(Ask::Send)),
        (b"hwreport\0--print\0x", Err(Refused::TooMany)),
    ];
    for (words, want) in cases {
        let blob = [HEADER, words].concat();
        assert_eq!(ask(handed(&blob)), want, "{words:?}");
        assert_eq!(ask(handed(&blob)), ask(words));
    }
}

#[test]
fn a_header_with_no_end_word_stays_words_and_is_refused() {
    let open = b"\x01nonos-start/1\0env=HOME=/home/nonos\0hwreport\0--print";
    assert_eq!(handed(open), &open[..]);
    assert_eq!(ask(handed(open)), Err(Refused::TooMany));
}
