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
//! A jury takedown read from the registry: a refuted claim of an anchor
//! withdraws the release whatever else is read, a claim of another pair or
//! in another state does not, and claim words of another shape are
//! dropped. A refutation after the release was reproduced is seen once the
//! reading is due.

use alloc::vec::Vec;

use nonos_market_proto::Rebuilt;

use super::rebuilt_fixture::{ask_claim, ask_reproduced, claim, serve, A, B, DIGEST, OPEN, UPHELD};
use super::words::{word, CHAIN, MS, NOW};
use crate::work::{WorkCache, REBUILT_REFRESH_AFTER, REFUTED};

#[test]
fn a_refuted_claim_withdraws_the_release_whatever_else_is_read() {
    let mut c = WorkCache::default();
    c.rebuilt(CHAIN, &[A, B], DIGEST, NOW);
    serve(&mut c, &[A], &[(A, UPHELD), (B, REFUTED)], MS);
    assert_eq!(c.rebuilt(CHAIN, &[A, B], DIGEST, NOW), Rebuilt::Withdrawn);
    assert_eq!(c.rebuilt(CHAIN, &[B, A], DIGEST, NOW), Rebuilt::Withdrawn, "in any order");
    assert_eq!(c.rebuilt(CHAIN, &[A], DIGEST, NOW), Rebuilt::Reproduced);
    let mut c = WorkCache::default();
    c.rebuilt(CHAIN, &[B, A], DIGEST, NOW);
    serve(&mut c, &[], &[(B, OPEN), (A, REFUTED)], MS);
    assert_eq!(c.rebuilt(CHAIN, &[B, A], DIGEST, NOW), Rebuilt::Withdrawn, "refuted last");
}

#[test]
fn only_a_refuted_claim_of_the_same_pair_withdraws() {
    for (words, why) in [
        (claim(B, REFUTED), "a claim of another anchor"),
        (claim(A, OPEN), "open"),
        (claim(A, UPHELD), "upheld"),
        (claim([0; 32], 0), "no claim"),
    ] {
        let mut c = WorkCache::default();
        c.rebuilt(CHAIN, &[A], DIGEST, NOW);
        assert_eq!(c.next(MS), ask_reproduced(A));
        assert_eq!(c.on_answer(Some(Vec::from([word(0)])), MS), ask_claim(A));
        c.on_answer(Some(words), MS);
        assert_eq!(c.rebuilt(CHAIN, &[A], DIGEST, NOW), Rebuilt::NotReproduced, "{why}");
    }
    let mut other = claim(A, REFUTED);
    other[2] = [0xee; 32];
    let mut c = WorkCache::default();
    c.rebuilt(CHAIN, &[A], DIGEST, NOW);
    c.next(MS);
    c.on_answer(Some(Vec::from([word(0)])), MS);
    c.on_answer(Some(other), MS);
    assert_eq!(c.rebuilt(CHAIN, &[A], DIGEST, NOW), Rebuilt::NotReproduced, "another digest");
}

#[test]
fn claim_words_of_another_shape_are_dropped() {
    let mut offset = claim(A, REFUTED);
    offset[0] = word(64);
    let mut state = claim(A, REFUTED);
    state[3][0] = 1;
    for bad in [offset, state, claim(A, REFUTED)[..3].to_vec()] {
        let mut c = WorkCache::default();
        c.rebuilt(CHAIN, &[A], DIGEST, NOW);
        c.next(MS);
        c.on_answer(Some(Vec::from([word(0)])), MS);
        c.on_answer(Some(bad), MS);
        assert_eq!(c.rebuilt(CHAIN, &[A], DIGEST, NOW), Rebuilt::Unread);
    }
}

#[test]
fn a_refutation_after_a_rebuild_is_seen_when_read_again() {
    let mut c = WorkCache::default();
    c.rebuilt(CHAIN, &[A], DIGEST, NOW);
    serve(&mut c, &[A], &[(A, OPEN)], MS);
    assert_eq!(c.rebuilt(CHAIN, &[A], DIGEST, NOW), Rebuilt::Reproduced);
    let later = NOW + REBUILT_REFRESH_AFTER;
    c.rebuilt(CHAIN, &[A], DIGEST, later);
    serve(&mut c, &[], &[(A, REFUTED)], later * 1000);
    assert_eq!(c.rebuilt(CHAIN, &[A], DIGEST, later), Rebuilt::Withdrawn);
}
