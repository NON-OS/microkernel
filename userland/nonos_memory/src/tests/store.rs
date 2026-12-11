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
//! The store keeps what it is told sealed, one key a record, and keeps
//! nothing of a record it refused or forgot.

use alloc::vec::Vec;

use super::fixtures::{key, nonce, PROJECT_A, PROJECT_B};
use super::table::{NONCE, ROOT};
use crate::{seal_table, MemoryError, RecordId, Store};

const BUILD: &[u8] = b"build of crate alpha passed";
const LEASE: &[u8] = b"note: renew the lease";

fn two() -> (Store, RecordId, RecordId) {
    let mut s = Store::new();
    let a = s.remember(PROJECT_A, BUILD, key(1), &nonce(1)).expect("kept");
    let b = s.remember(PROJECT_B, LEASE, key(2), &nonce(2)).expect("kept");
    (s, a, b)
}

#[test]
fn what_is_remembered_reads_back_and_is_sealed_under_its_own_key() {
    let (s, a, b) = two();
    assert_eq!(s.read(PROJECT_A, a).as_deref(), Ok(BUILD));
    assert_eq!(s.read(PROJECT_B, b).as_deref(), Ok(LEASE));
    assert_eq!(s.read(PROJECT_B, a), Err(MemoryError::NoKey), "a record is of its label");
    let blob = &s.parts[&PROJECT_A].blobs[&a];
    assert!(!blob.windows(5).any(|w| w == b"alpha"), "the sealed bytes hold no word of it");
    let keys: Vec<&[u8; 32]> = s.keys().each_key().collect();
    assert!(keys.len() == 2 && keys[0] != keys[1]);
}

#[test]
fn a_forgotten_record_is_gone_from_the_keys_the_bytes_and_the_words() {
    let (mut s, a, b) = two();
    assert!(s.forget(PROJECT_A, a) && !s.forget(PROJECT_A, a));
    assert_eq!(s.read(PROJECT_A, a), Err(MemoryError::NoKey));
    assert!(!s.parts.contains_key(&PROJECT_A), "an empty label has no partition");
    assert!(s.recall(&[PROJECT_A, PROJECT_B], b"alpha build", 5).is_empty());
    assert_eq!(s.read(PROJECT_B, b).as_deref(), Ok(LEASE));
    assert_eq!(s.len(), 1);
}

#[test]
fn the_words_of_a_forgotten_record_leave_the_index_of_its_label() {
    let (mut s, a, _) = two();
    let kept = s.remember(PROJECT_A, b"alpha ships", key(3), &nonce(3)).expect("kept");
    assert_eq!(s.recall(&[PROJECT_A], b"alpha crate", 5).len(), 2);
    assert!(s.forget(PROJECT_A, a));
    let found = s.recall(&[PROJECT_A], b"alpha crate passed", 5);
    assert_eq!(found.len(), 1, "only the record that is left: {found:?}");
    assert_eq!((found[0].record, found[0].score), (kept, 1));
}

#[test]
fn a_forgotten_label_takes_every_record_of_it() {
    let (mut s, _, b) = two();
    let c = s.remember(PROJECT_B, b"mail draft to the printer", key(3), &nonce(3)).expect("kept");
    assert_eq!(s.forget_label(PROJECT_B), 2);
    assert_eq!(s.read(PROJECT_B, b), Err(MemoryError::NoKey));
    assert_eq!(s.read(PROJECT_B, c), Err(MemoryError::NoKey));
    assert!(s.recall(&[PROJECT_B], b"lease printer", 5).is_empty());
    assert_eq!(s.len(), 1);
}

#[test]
fn a_refused_key_or_nonce_keeps_nothing() {
    let (mut s, _, _) = two();
    assert_eq!(s.remember(PROJECT_A, b"secret", [0; 32], &nonce(4)), Err(MemoryError::NoEntropy));
    assert_eq!(s.remember(PROJECT_A, b"secret", key(4), &[0; 12]), Err(MemoryError::NoEntropy));
    assert_eq!(s.len(), 2);
    assert!(s.recall(&[PROJECT_A], b"secret", 5).is_empty());
    let next = s.remember(PROJECT_A, b"kept", key(5), &nonce(5)).expect("kept");
    assert_eq!(next, RecordId(2), "a refused record takes no id");
}

#[test]
fn the_keys_of_an_amnesic_store_are_never_sealed() {
    let mut s = Store::amnesic();
    let a = s.remember(PROJECT_A, BUILD, key(1), &nonce(1)).expect("kept");
    assert_eq!(s.read(PROJECT_A, a).as_deref(), Ok(BUILD));
    assert_eq!(seal_table(s.keys(), 1, &ROOT, &NONCE).err(), Some(MemoryError::Amnesic));
    assert!(seal_table(two().0.keys(), 1, &ROOT, &NONCE).is_ok());
}
