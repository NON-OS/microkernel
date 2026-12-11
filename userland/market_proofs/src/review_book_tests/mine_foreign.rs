// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A review planted among the reviews written here is never kept as one:
//! only a review signed by the review key of this machine, naming a receipt
//! only this machine makes, is.

use super::fixture::{key, signed, PACKAGE};
use crate::reviews_book::NotPut;
use crate::reviews_mine::{Mine, NotMine, Writer};
use crate::reviews_pool::Pool;
use crate::reviews_writer::{receipt, receipt_key, written};

const FOREIGN: Result<(), NotMine> = Err(NotMine::NotPut(NotPut::Foreign));

fn by_machine(seed: u8) -> Writer {
    let kp = key(seed);
    Writer { key: kp.public, receipts: receipt_key(&kp.private) }
}

fn ours(seed: u8, listing: &str) -> Vec<u8> {
    written(&key(seed), (listing.as_bytes(), PACKAGE), 4, b"Good.", 1_800_000_000).expect("ok")
}

#[test]
fn only_a_review_by_this_machine_is_kept_as_written_here() {
    let mut mine = Mine::default();
    assert_eq!(mine.put(&ours(1, "community.notes")), FOREIGN, "no key known yet");
    mine.set_writer(by_machine(1));
    assert_eq!(mine.put(&ours(1, "community.notes")), Ok(()));
    assert_eq!(mine.put(&ours(2, "community.other")), FOREIGN, "another machine");
    let receipt_byte = receipt(&key(1).private, b"community.notes", &PACKAGE)[0];
    let copied = signed(1, "community.copied", receipt_byte, 1_800_000_000);
    assert_eq!(mine.put(&copied), FOREIGN, "this key, a receipt not made here");
    let mut resigned = nonos_review::read(&ours(1, "community.notes")).expect("a review");
    (resigned.key, resigned.written_at) = (key(2).public, 1_800_000_001);
    let resigned = nonos_review::sign(&resigned, &key(2)).expect("signs");
    assert_eq!(mine.put(&resigned), FOREIGN, "a receipt of this machine, signed by another");
    assert_eq!(mine.records().len(), 1);
}

#[test]
fn a_file_with_planted_reviews_comes_back_without_them() {
    let (good, planted) = (ours(1, "community.notes"), ours(2, "community.other"));
    let mut mine = Mine::default();
    mine.set_writer(by_machine(1));
    let refused = mine.reload(&[&planted, &good]);
    assert_eq!(refused, vec![NotPut::Foreign]);
    assert_eq!(mine.records(), vec![&good[..]]);
}
