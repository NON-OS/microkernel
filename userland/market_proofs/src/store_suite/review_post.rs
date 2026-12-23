// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! After the shell raised the review prompt: the words for each answer,
//! and the reviews read again until they show the one posted.

use super::fixture::listing;
use crate::store::asked::Asked;
use crate::store::fill_order::{await_post, recheck, RECHECK_MS, TRUST_RECHECKS};
use crate::store::review_said::{draft_refused, said, Post};
use crate::store::reviews::{shows, Reviews, Said};

#[test]
fn each_answer_is_said_in_words() {
    let cases: [(Post, &[u8]); 9] = [
        (Post::Said(0), b"read your review on the screen and click Post to sign and share it"),
        (Post::Said(-16), b"another prompt is open: answer it, then press Enter"),
        (Post::Said(-1), b"the system did not ask: only the Marketplace may ask it"),
        (Post::Said(-22), b"the system did not ask: it refused these words or stars"),
        (Post::Said(-5), b"the system did not ask: the desktop refused the request"),
        (Post::Silent, b"the system did not ask: the desktop did not answer"),
        (Post::NoStars, b"pick the stars first: left and right"),
        (Post::NotInstalled, b"install it first: a review is of an app installed here"),
        (
            Post::NotKept,
            "this boot keeps nothing: reviews are written on a NØNOS installed to a disk"
                .as_bytes(),
        ),
    ];
    for (post, words) in cases {
        assert_eq!(said(post), words);
        assert_eq!(Asked::Review(post).label(), words);
    }
}

#[test]
fn a_draft_opens_only_for_an_install_on_a_boot_that_keeps_it() {
    assert_eq!(draft_refused(false, true), Some(Post::NotInstalled));
    assert_eq!(draft_refused(false, false), Some(Post::NotInstalled), "installed is said first");
    assert_eq!(draft_refused(true, false), Some(Post::NotKept), "a live boot keeps no review key");
    assert_eq!(draft_refused(true, true), None);
}

fn reviews(here: bool, stars: u8, text: &[u8]) -> Reviews {
    let said = Said { stars, text: text.to_vec(), other_release: false, here };
    Reviews {
        count: 1,
        others: usize::from(!here),
        tenths: 10 * usize::from(stars),
        newest: vec![said],
    }
}

#[test]
fn only_a_review_written_here_with_those_words_shows_the_post() {
    let posted = (4, b"Good".to_vec());
    assert!(shows(Some(&reviews(true, 4, b"Good")), &posted));
    assert!(!shows(None, &posted), "no reviews read");
    assert!(!shows(Some(&reviews(false, 4, b"Good")), &posted), "from another machine");
    assert!(!shows(Some(&reviews(true, 3, b"Good")), &posted), "the review it replaced");
    assert!(!shows(Some(&reviews(true, 4, b"Bad")), &posted), "other words");
}

#[test]
fn reviews_are_read_again_until_the_post_shows_or_the_cap() {
    let mut l = listing(b"community.hello", b"Hello");
    await_post(&mut l.known, 4, b"Good".to_vec(), 1_000);
    assert_eq!((l.known.recheck_at, l.known.rechecks), (Some(1_000 + RECHECK_MS), 0));
    for n in 1..=TRUST_RECHECKS {
        recheck(&mut l.known, 0);
        assert_eq!((l.known.recheck_at, l.known.rechecks), (Some(RECHECK_MS), n));
    }
    recheck(&mut l.known, 0);
    assert_eq!((l.known.recheck_at, l.known.posting.is_none()), (None, true), "past the cap");
    await_post(&mut l.known, 4, b"Good".to_vec(), 0);
    l.known.reviews = Some(reviews(true, 4, b"Good"));
    recheck(&mut l.known, 0);
    assert_eq!((l.known.recheck_at, l.known.posting.is_none()), (None, true), "shown: done");
}
