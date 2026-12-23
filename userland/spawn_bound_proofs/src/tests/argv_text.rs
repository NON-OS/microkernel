// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The words of an argv as text (`argv_text.rs`): each word as sent, an
//! empty one kept; one word that is not UTF-8 refuses them all, so no word
//! is longer installed than it was measured.

use crate::argv_bound::joined_len;
use crate::argv_text::text_words;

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
