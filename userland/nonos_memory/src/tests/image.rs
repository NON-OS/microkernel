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
//! The store as an image for a disk: what comes back is what was kept,
//! and an id is never handed out twice.

use super::fixtures::{key, nonce, PROJECT_A, PROJECT_B};
use crate::{KeyTable, MemoryError, RecordId, Store};

const BUILD: &[u8] = b"build of crate alpha passed";
const LEASE: &[u8] = b"note: renew the lease";
const EDIT: &[u8] = b"edit to src/main.rs";

pub fn three() -> (Store, [RecordId; 3]) {
    let mut s = Store::new();
    let a = s.remember(PROJECT_B, LEASE, key(2), &nonce(2)).expect("kept");
    let b = s.remember(PROJECT_A, BUILD, key(1), &nonce(1)).expect("kept");
    let c = s.remember(PROJECT_A, EDIT, key(3), &nonce(3)).expect("kept");
    (s, [a, b, c])
}

pub fn table(s: &Store) -> KeyTable {
    let mut keys = KeyTable::new();
    for (l, r, k) in s.keys().entries() {
        assert_eq!(keys.insert(l, r, *k), Ok(()));
    }
    keys
}

#[test]
fn a_store_comes_back_from_its_image_with_its_reads_its_words_and_its_ids() {
    let (s, [a, b, c]) = three();
    let image = s.image().expect("a store with keys has an image");
    assert!(!image.windows(5).any(|w| w == b"alpha"), "the image holds no word");
    let mut back = Store::load(table(&s), &image).expect("its own image loads");
    assert_eq!(back.len(), 3);
    assert_eq!(back.read(PROJECT_B, a).as_deref(), Ok(LEASE));
    assert_eq!(back.read(PROJECT_A, b).as_deref(), Ok(BUILD));
    assert_eq!(back.read(PROJECT_A, c).as_deref(), Ok(EDIT));
    let found = back.recall(&[PROJECT_A, PROJECT_B], b"alpha build", 5);
    assert_eq!(found, s.recall(&[PROJECT_A, PROJECT_B], b"alpha build", 5));
    let d = back.remember(PROJECT_A, b"late", key(4), &nonce(4)).expect("kept");
    assert!(d.0 > c.0, "an id is never handed out twice");
    assert_eq!(back.image(), Store::load(table(&back), &back.image().unwrap()).unwrap().image());
}

#[test]
fn a_record_forgotten_after_the_image_does_not_load() {
    let (mut s, [a, b, c]) = three();
    let image = s.image().expect("image");
    assert!(s.forget(PROJECT_A, b));
    let back = Store::load(table(&s), &image).expect("loads");
    assert_eq!(back.read(PROJECT_A, b), Err(MemoryError::NoKey), "the forget holds");
    assert!(back.recall(&[PROJECT_A], b"alpha", 5).is_empty());
    assert_eq!(back.read(PROJECT_B, a).as_deref(), Ok(LEASE));
    assert_eq!(back.read(PROJECT_A, c).as_deref(), Ok(EDIT));
    assert_eq!(back.keys().len(), 2);
}

#[test]
fn an_image_older_than_its_table_is_refused_and_ids_run_out_without_reuse() {
    let (mut s, _) = three();
    let image = s.image().expect("image");
    _ = s.remember(PROJECT_B, b"late", key(4), &nonce(4)).expect("kept");
    let bad = Err(MemoryError::BadImage);
    assert_eq!(Store::load(table(&s), &image).map(|_| ()), bad);
    let mut last = s.image().expect("image");
    last[12..20].copy_from_slice(&u64::MAX.to_le_bytes());
    let mut back = Store::load(table(&s), &last).expect("a raised next only skips ids");
    let got = back.remember(PROJECT_A, b"one more", key(5), &nonce(5));
    assert_eq!(got, Err(MemoryError::Exhausted));
    assert_eq!(back.len(), 4, "nothing is kept of a refused record");
}
