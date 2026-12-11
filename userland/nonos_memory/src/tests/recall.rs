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
//! The record keys, one partition per label.
//! Recall ranks what the caller is granted and nothing else: over a
//! thousand queries, a store that also holds another label answers exactly
//! as a store that never held it.

use alloc::vec::Vec;

use super::fixtures::{key, nonce, PROJECT_A, PROJECT_B};
use crate::{Label, Store};

const A: [&[u8]; 4] = [
    b"build of crate alpha passed",
    b"edit to src/main.rs in alpha",
    b"terminal: cargo test, two tests failed",
    b"the build of beta failed on the lease test",
];
const B: [&[u8]; 3] =
    [b"mail draft to the printer", b"note: renew the lease", b"password of the bank is tulip"];
const WORDS: [&[u8]; 12] = [
    b"alpha",
    b"build",
    b"test",
    b"failed",
    b"lease",
    b"printer",
    b"password",
    b"tulip",
    b"bank",
    b"the",
    b"mail",
    b"renew",
];

/// A store of the A texts, with the B texts between them when `both`.
fn store(both: bool) -> Store {
    let mut s = Store::new();
    for i in 0..A.len() {
        let seed = i as u8 * 2 + 1;
        s.remember(PROJECT_A, A[i], key(seed), &nonce(seed)).expect("kept");
        if both && i < B.len() {
            s.remember(PROJECT_B, B[i], key(seed + 1), &nonce(seed + 1)).expect("kept");
        }
    }
    s
}

/// What a recall returns, as texts and scores.
fn told(s: &Store, granted: &[Label], query: &[u8], k: usize) -> Vec<(Vec<u8>, u32)> {
    let hits = s.recall(granted, query, k);
    hits.iter().map(|h| (s.read(h.label, h.record).expect("a hit opens"), h.score)).collect()
}

#[test]
fn the_best_match_is_first_then_the_newer_and_no_more_than_k() {
    let s = store(true);
    let found = told(&s, &[PROJECT_A], b"Build, ALPHA!", 5);
    let texts: Vec<&[u8]> = found.iter().map(|(t, _)| t.as_slice()).collect();
    assert_eq!(texts, [A[0], A[3], A[1]], "two words, then one word newest first");
    assert_eq!(found[0].1, 2);
    assert_eq!(told(&s, &[PROJECT_A], b"build alpha", 1).len(), 1);
    assert!(told(&s, &[PROJECT_A], b"a b zebra", 5).is_empty());
}

#[test]
fn a_label_not_granted_changes_no_answer_over_a_thousand_queries() {
    let (with, without) = (store(true), store(false));
    let mut x = 0x2545_f491u32;
    let mut asked = 0;
    for _ in 0..1000 {
        let mut query = Vec::new();
        for _ in 0..3 {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            query.extend_from_slice(WORDS[x as usize % WORDS.len()]);
            query.push(b' ');
        }
        let k = 1 + x as usize % 4;
        let hits = with.recall(&[PROJECT_A], &query, k);
        assert!(hits.iter().all(|h| h.label == PROJECT_A));
        assert_eq!(told(&with, &[PROJECT_A], &query, k), told(&without, &[PROJECT_A], &query, k));
        asked += usize::from(!with.recall(&[PROJECT_B], &query, k).is_empty());
    }
    assert!(asked > 500, "the queries do reach the other label when it is granted: {asked}");
}

#[test]
fn nothing_is_recalled_without_a_grant_and_a_grant_named_twice_counts_once() {
    let s = store(true);
    assert!(s.recall(&[], b"password tulip lease", 5).is_empty());
    assert!(s.recall(&[Label(1234)], b"password tulip lease", 5).is_empty());
    let once = s.recall(&[PROJECT_B], b"lease", 5);
    assert_eq!(s.recall(&[PROJECT_B, PROJECT_B], b"lease", 5), once);
    assert_eq!(once.len(), 1);
    assert_eq!(s.recall(&[PROJECT_A, PROJECT_B], b"lease", 5).len(), 2);
}
