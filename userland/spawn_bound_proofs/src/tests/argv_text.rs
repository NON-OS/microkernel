// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The words of an argv as text (`argv_text.rs`): each word as sent, an
//! empty one kept; one word that is not UTF-8 refuses them all, so no word
//! is longer installed than it was measured.

use crate::argv_bound::{joined_len, ARGV_BYTES_MAX, ARGV_WORDS_MAX};
use crate::argv_text::{split_words, text_words};

#[test]
fn text_words_are_the_words_as_sent() {
    let raw: [&[u8]; 4] = [b"prog", b"", b"-c", "\u{e9}t\u{e9}".as_bytes()];
    let words = text_words(&raw).expect("text");
    assert_eq!(words, ["prog", "", "-c", "\u{e9}t\u{e9}"]);
    let sent: usize = raw.iter().map(|w| w.len()).sum::<usize>() + raw.len() - 1;
    assert_eq!(joined_len(&words), sent, "the words joined are the bytes sent");
}

#[test]
fn one_word_that_is_not_text_refuses_them_all() {
    for bad in [b"\xff".as_slice(), b"a\x80", b"\xe2\x82", b"\xc0\xaf"] {
        let raw = [b"prog".as_slice(), bad, b"x"];
        assert_eq!(text_words(&raw), None, "{bad:?}");
    }
    assert_eq!(text_words(&[]), Some(Vec::new()), "no words");
}

/// A blob of NULs inside `ARGV_BYTES_MAX` is refused before its words are
/// kept, empty words counted where they are kept and not where dropped.
#[test]
fn words_past_the_bound_are_refused_before_any_is_kept() {
    let at = vec![0u8; ARGV_WORDS_MAX - 1];
    assert_eq!(split_words(&at, true).map(|w| w.len()), Some(ARGV_WORDS_MAX));
    let nuls = vec![0u8; ARGV_BYTES_MAX];
    assert_eq!(split_words(&nuls, true), None, "32769 empty words");
    assert_eq!(split_words(&nuls, false), Some(Vec::new()), "dropped, none kept");
    let many: Vec<u8> = b"a\0".repeat(ARGV_WORDS_MAX + 1);
    assert_eq!(split_words(&many, false), None, "one word past");
    let fit = &many[..2 * ARGV_WORDS_MAX];
    assert_eq!(split_words(fit, false).map(|w| w.len()), Some(ARGV_WORDS_MAX));
    let words = split_words(b"prog\0\0-c", true).expect("in bounds");
    assert_eq!(words, [&b"prog"[..], b"", b"-c"], "the words as sent");
}

/// Beside a start header the two hwcap words `set_argv` adds count, on
/// every arch, so a header blob is held two words short of the bound.
#[test]
fn a_header_blob_keeps_room_for_the_hwcap_words() {
    let header = b"\x01nonos-start/1\0env=A=1\0\x01".to_vec();
    let with = |n: usize| [header.clone(), b"\0a".repeat(n)].concat();
    let room = ARGV_WORDS_MAX - 3 - 2;
    assert_eq!(split_words(&with(room), true).map(|w| w.len()), Some(ARGV_WORDS_MAX - 2));
    assert_eq!(split_words(&with(room + 1), true), None, "one past, the hwcap words counted");
    assert_eq!(split_words(&with(room + 1), false), None, "dropped or kept alike");
    let plain = b"a\0".repeat(ARGV_WORDS_MAX - 1);
    assert!(split_words(&[plain, b"a".to_vec()].concat(), true).is_some(), "no header, no room");
}
