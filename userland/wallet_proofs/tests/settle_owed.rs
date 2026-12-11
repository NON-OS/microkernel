// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The drain of capsule_nox_settle: which vouchers a settle() carries, from
//! deposited, settled and closed of each channel, and an answer of the
//! wrong count refused rather than read short.

extern crate alloc;

#[path = "../../capsule_nox_settle/src/drain/owed_pick.rs"]
pub mod owed_pick;
#[path = "../../capsule_nox_settle/src/chain/words.rs"]
pub mod words;
pub mod chain {
    pub use crate::words::{word_bool, word_u128};
}

use nonos_payment_proto::VoucherRecord;
use nonos_settle_proto::{EPROTO, SETTLED_MAX};
use owed_pick::owed_of;

fn word(v: u128) -> Vec<u8> {
    [[0; 16], v.to_be_bytes()].concat()
}

fn voucher(n: u8, cumulative: u128) -> VoucherRecord {
    VoucherRecord {
        channel_id: [n; 32],
        payer: [1; 20],
        payee: [2; 20],
        listing_id: [3; 32],
        unit: [4; 32],
        cumulative,
        seq: 1,
        expiry: 2_000_000_000,
        usage_root: [5; 32],
        sig: [6; 65],
    }
}

/// Deposited, settled and closed of one channel.
fn reads(deposited: u128, settled: u128, closed: u128) -> Vec<Vec<u8>> {
    vec![word(deposited), word(settled), word(closed)]
}

#[test]
fn only_an_open_funded_channel_settled_below_the_voucher_is_owed() {
    let all = [voucher(1, 50), voucher(2, 50), voucher(3, 50), voucher(4, 50), voucher(5, 50)];
    let words = [reads(100, 10, 0), reads(0, 10, 0), reads(100, 10, 1), reads(100, 50, 0)]
        .into_iter()
        .chain([reads(100, 60, 0)])
        .flatten()
        .collect::<Vec<_>>();
    let owed = owed_of(&all, &words).unwrap();
    assert_eq!(owed.iter().map(|r| r.channel_id[0]).collect::<Vec<_>>(), vec![1]);
}

#[test]
fn no_more_than_one_settle_carries() {
    let all: Vec<_> = (0..SETTLED_MAX as u8 + 3).map(|n| voucher(n, 9)).collect();
    let words: Vec<_> = all.iter().flat_map(|_| reads(100, 0, 0)).collect();
    let owed = owed_of(&all, &words).unwrap();
    assert_eq!(owed.len(), SETTLED_MAX);
    assert_eq!(owed[..], all[..SETTLED_MAX], "the first, in order");
}

#[test]
fn an_answer_short_long_or_off_its_type_is_refused() {
    let all = [voucher(1, 50), voucher(2, 50)];
    let words: Vec<_> = [reads(100, 10, 0), reads(100, 10, 0)].concat();
    assert_eq!(owed_of(&all, &words).map(|o| o.len()), Ok(2));
    assert_eq!(owed_of(&all, &words[..3]), Err(EPROTO), "the second voucher unread");
    assert_eq!(owed_of(&all, &[words.clone(), vec![word(1)]].concat()), Err(EPROTO), "a word over");
    assert_eq!(owed_of(&all, &[reads(100, 10, 2), reads(100, 10, 0)].concat()), Err(EPROTO));
    let mut high = words.clone();
    high[1][0] = 1;
    assert_eq!(owed_of(&all, &high), Err(EPROTO), "settled past u128");
    assert_eq!(owed_of(&[], &[]), Ok(vec![]));
}
