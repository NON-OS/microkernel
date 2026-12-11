// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! CHANNEL_STATE of capsule_nox_settle: the meter freezes on settled, so a
//! channel reads only when the second host says the same settled word for
//! word, and every word is its type.

extern crate alloc;

#[path = "../../capsule_nox_settle/src/chain/channel.rs"]
pub mod channel;
#[path = "../../capsule_nox_settle/src/chain/words.rs"]
pub mod words;

use channel::channel_of;
use nonos_settle_proto::{ChannelState, EIO, EPROTO};

fn word(v: u128) -> Vec<u8> {
    [[0; 16], v.to_be_bytes()].concat()
}

fn first() -> Vec<Vec<u8>> {
    vec![word(500), word(120), word(1_900_000_000), word(0)]
}

#[test]
fn two_hosts_that_agree_give_the_channel() {
    let got = channel_of(&first(), &[word(120)]);
    let want = ChannelState { deposited: 500, settled: 120, expiry: 1_900_000_000, closed: false };
    assert_eq!(got, Ok(want));
}

#[test]
fn a_second_host_that_says_another_settled_is_eio() {
    for other in [word(119), word(121), word(0), word(u128::MAX)] {
        assert_eq!(channel_of(&first(), &[other]), Err(EIO));
    }
    let mut high = word(120);
    high[0] = 1;
    assert_eq!(channel_of(&first(), &[high]), Err(EIO), "the same low half is not agreement");
}

#[test]
fn a_word_off_its_type_or_a_count_off_is_eproto() {
    let mut closed = first();
    closed[3] = word(2);
    assert_eq!(channel_of(&closed, &[word(120)]), Err(EPROTO), "closed is no bool");
    let mut expiry = first();
    expiry[2] = word(u128::from(u64::MAX) + 1);
    assert_eq!(channel_of(&expiry, &[word(120)]), Err(EPROTO), "past u64");
    let mut short = first();
    short[0].pop();
    assert_eq!(channel_of(&short, &[word(120)]), Err(EPROTO), "a word cut short");
    assert_eq!(channel_of(&first()[..3], &[word(120)]), Err(EPROTO));
    assert_eq!(channel_of(&first(), &[]), Err(EPROTO), "no second read");
    assert_eq!(channel_of(&first(), &[word(120), word(120)]), Err(EPROTO));
}
