// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The review draft of the Marketplace: what each key does, that no key
//! puts a character the review prompt refuses, and the ask it sends.

use nonos_app_skeleton::{KEY_BACKSPACE, KEY_DOWN, KEY_ENTER, KEY_ESC, KEY_LEFT, KEY_RIGHT};
use nonos_market_proto::{parse_write_review, write_review_body};
use nonos_review::text_ok;

use crate::store::draft::{Draft, Typed, NO_STARS, TEXT_MOST};

fn typed(draft: &mut Draft, text: &[u8]) {
    for &c in text {
        assert_eq!(draft.key(u32::from(c)), Typed::Changed);
    }
}

#[test]
fn stars_are_never_given_until_picked_and_stay_one_to_five() {
    let mut d = Draft::new(b"community.hello");
    assert_eq!((d.stars, d.body()), (None, None), "no stars, nothing to send");
    assert_eq!(d.stars_line(), NO_STARS);
    assert_eq!(d.key(KEY_RIGHT), Typed::Changed);
    assert_eq!(d.stars, Some(5), "right from none is five");
    assert_eq!(d.key(KEY_RIGHT), Typed::Kept, "five is the most");
    for want in [4, 3, 2, 1] {
        assert_eq!(d.key(KEY_LEFT), Typed::Changed);
        assert_eq!(d.stars, Some(want));
    }
    assert_eq!(d.key(KEY_LEFT), Typed::Kept, "one is the least");
    assert_eq!(d.stars_line(), b"1 of 5 stars");
    let mut d = Draft::new(b"community.hello");
    d.key(KEY_LEFT);
    assert_eq!(d.stars, Some(1), "left from none is one");
    d.key(KEY_RIGHT);
    assert_eq!(d.stars_line(), b"2 of 5 stars");
}

#[test]
fn words_are_typed_and_taken_back_up_to_the_most() {
    let mut d = Draft::new(b"community.hello");
    typed(&mut d, b"Quick, does what it says. 10/10!");
    assert_eq!(d.text, b"Quick, does what it says. 10/10!", "digits are words, not stars");
    assert_eq!(d.stars, None);
    assert_eq!(d.key(KEY_BACKSPACE), Typed::Changed);
    assert_eq!(d.text, b"Quick, does what it says. 10/10");
    let mut d = Draft::new(b"community.hello");
    typed(&mut d, &[b'x'; TEXT_MOST]);
    assert_eq!(d.key(u32::from(b'y')), Typed::Kept, "past the most");
    assert_eq!(d.text.len(), TEXT_MOST);
    let mut empty = Draft::new(b"community.hello");
    assert_eq!(empty.key(KEY_BACKSPACE), Typed::Kept);
}

#[test]
fn no_key_puts_a_character_the_prompt_refuses() {
    let mut d = Draft::new(b"community.hello");
    let codes = (0u32..0x400).chain([0xFF00, 0x1_0000, 0x8000_0000, u32::MAX]);
    for code in codes.filter(|c| ![KEY_ENTER, KEY_ESC, KEY_BACKSPACE].contains(c)) {
        d.key(code);
        assert!(text_ok(&d.text) && !d.text.contains(&b'\n'), "code {code:#x}");
    }
    assert!(d.text.iter().all(|c| (0x20..0x7F).contains(c)), "printable only");
    assert_eq!(d.text.len(), 0x7F - 0x20, "each printable once");
}

#[test]
fn enter_posts_esc_cancels_and_others_keep() {
    let mut d = Draft::new(b"community.hello");
    assert_eq!(d.key(KEY_ENTER), Typed::Post);
    assert_eq!(d.key(KEY_ESC), Typed::Cancel);
    assert_eq!(d.key(KEY_DOWN), Typed::Kept);
    d.key(KEY_RIGHT);
    typed(&mut d, b"Fine");
    let body = d.body().unwrap();
    assert_eq!(body, write_review_body(b"community.hello", 5, b"Fine").unwrap());
    assert_eq!(parse_write_review(&body), Some((&b"community.hello"[..], 5, &b"Fine"[..])));
}
