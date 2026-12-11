// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.
//! The registry reads of OP_GET_REBUILT: nothing asked without an anchor,
//! a package or a chain; `reproduced` and the claim read for each anchor
//! word; one reproduced enough in any order; a word that is not one ABI
//! bool dropped; the readings refreshed and bounded.

use alloc::vec::Vec;

use nonos_market_proto::Rebuilt;

use super::rebuilt_fixture::{ask_claim, ask_reproduced, claim, serve, A, B, DIGEST, OPEN};
use super::words::{word, CHAIN, MS, NOW};
use crate::work::{WorkCache, REBUILT_MAX, REBUILT_REFRESH_AFTER};

#[test]
fn without_an_anchor_a_package_or_a_chain_nothing_is_asked() {
    let mut c = WorkCache::default();
    for (chain, anchors, digest) in [
        (CHAIN, &[][..], DIGEST),
        (CHAIN, &[[0; 32]][..], DIGEST),
        (CHAIN, &[A][..], [0; 32]),
        (0, &[A][..], DIGEST),
    ] {
        assert_eq!(c.rebuilt(chain, anchors, digest, NOW), Rebuilt::NoAnchor);
    }
    assert_eq!(c.next(MS), None);
}

#[test]
fn each_anchor_is_read_twice_and_one_reproduced_is_enough() {
    let mut c = WorkCache::default();
    assert_eq!(c.rebuilt(CHAIN, &[A, [0; 32], B], DIGEST, NOW), Rebuilt::Unread);
    assert_eq!(c.next(MS), ask_reproduced(A));
    assert_eq!(c.on_answer(Some(Vec::from([word(0)])), MS), ask_claim(A));
    assert_eq!(c.rebuilt(CHAIN, &[A], DIGEST, NOW), Rebuilt::Unread, "its claim not read yet");
    assert_eq!(c.on_answer(Some(claim(A, OPEN)), MS), ask_reproduced(B));
    assert_eq!(c.on_answer(Some(Vec::from([word(1)])), MS), ask_claim(B));
    assert_eq!(c.on_answer(Some(claim(B, OPEN)), MS), None);
    assert_eq!(c.rebuilt(CHAIN, &[A, B], DIGEST, NOW), Rebuilt::Reproduced);
    assert_eq!(c.rebuilt(CHAIN, &[B, A], DIGEST, NOW), Rebuilt::Reproduced, "in any order");
    assert_eq!(c.rebuilt(CHAIN, &[A], DIGEST, NOW), Rebuilt::NotReproduced);
    assert_eq!(c.next(MS), None, "fresh readings are not read again");
    c.rebuilt(CHAIN, &[[7; 32]; 12], DIGEST, NOW);
    assert_eq!(c.next(MS), ask_reproduced([7; 32]));
    assert!(c.on_answer(None, MS).is_some_and(|a| a.args.len() == 1), "then its claim, once");
    assert_eq!(c.on_answer(None, MS), None, "the same word is queued once");
}

#[test]
fn an_answer_that_is_not_one_bool_is_dropped() {
    let mut c = WorkCache::default();
    let mut high = word(1);
    high[0] = 1;
    for bad in [Vec::from([word(2)]), Vec::from([high]), Vec::from([word(1), word(1)]), Vec::new()]
    {
        c.rebuilt(CHAIN, &[A], DIGEST, NOW);
        assert_eq!(c.next(MS), ask_reproduced(A));
        // The claim is read the first time only: it stays fresh after.
        if let Some(next) = c.on_answer(Some(bad), MS) {
            assert_eq!(Some(next), ask_claim(A));
            c.on_answer(Some(claim(A, OPEN)), MS);
        }
        assert_eq!(c.rebuilt(CHAIN, &[A], DIGEST, NOW), Rebuilt::Unread);
    }
}

#[test]
fn a_reading_is_read_again_after_its_time() {
    let mut c = WorkCache::default();
    c.rebuilt(CHAIN, &[A], DIGEST, NOW);
    serve(&mut c, &[A], &[(A, OPEN)], MS);
    let later = NOW + REBUILT_REFRESH_AFTER;
    assert_eq!(c.rebuilt(CHAIN, &[A], DIGEST, later - 1), Rebuilt::Reproduced);
    assert_eq!(c.next(MS), None);
    assert_eq!(c.rebuilt(CHAIN, &[A], DIGEST, later), Rebuilt::Reproduced, "kept until read");
    serve(&mut c, &[], &[(A, OPEN)], later * 1000);
    assert_eq!(c.rebuilt(CHAIN, &[A], DIGEST, later), Rebuilt::NotReproduced);
}

#[test]
fn the_readings_are_bounded_the_oldest_leaving_first() {
    let mut c = WorkCache::default();
    for n in 0..=(REBUILT_MAX / 2) as u64 {
        let anchor = word(n as u128 + 1);
        c.rebuilt(CHAIN, &[anchor], DIGEST, NOW + n);
        serve(&mut c, &[anchor], &[], (NOW + n) * 1000);
    }
    assert_eq!(c.rebuilt(CHAIN, &[word(1)], DIGEST, NOW), Rebuilt::Unread, "the first left");
    assert_eq!(c.rebuilt(CHAIN, &[word(2)], DIGEST, NOW), Rebuilt::Reproduced);
}
