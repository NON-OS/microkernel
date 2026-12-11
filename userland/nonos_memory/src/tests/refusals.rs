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
//! What is refused: dead entropy, a second key, a changed or moved blob.

use alloc::vec;

use super::fixtures::{five, head, key, nonce, PROJECT_A, PROJECT_B};
use crate::{open, seal, KeyTable, MemoryError, RecordId, HEADER_LEN};

#[test]
fn an_all_zero_key_or_nonce_is_refused() {
    let mut keys = KeyTable::new();
    assert_eq!(keys.insert(PROJECT_A, RecordId(1), [0; 32]), Err(MemoryError::NoEntropy));
    assert!(keys.is_empty());
    assert_eq!(keys.insert(PROJECT_A, RecordId(1), key(1)), Ok(()));
    let mut out = [0u8; 64];
    let r = seal(&keys, head(PROJECT_A, 1), &[0; 12], b"x", &mut out);
    assert_eq!(r, Err(MemoryError::NoEntropy));
}

#[test]
fn a_record_gets_one_key_only() {
    let mut keys = KeyTable::new();
    assert_eq!(keys.insert(PROJECT_A, RecordId(4), key(1)), Ok(()));
    assert_eq!(keys.insert(PROJECT_A, RecordId(4), key(2)), Err(MemoryError::Duplicate));
    assert_eq!(keys.insert(PROJECT_B, RecordId(4), key(2)), Ok(()));
    assert_eq!(keys.len(), 2);
}

#[test]
fn a_record_without_a_key_does_not_seal() {
    let keys = KeyTable::new();
    let mut out = [0u8; 64];
    let r = seal(&keys, head(PROJECT_A, 1), &nonce(1), b"x", &mut out);
    assert_eq!(r, Err(MemoryError::NoKey));
}

#[test]
fn every_changed_byte_fails_the_tag_or_the_header() {
    let (keys, blobs) = five();
    let blob = &blobs[1];
    let mut out = vec![0u8; blob.len()];
    for at in 0..blob.len() {
        let mut bad = blob.clone();
        bad[at] ^= 0x01;
        let r = open(&keys, &bad, &mut out).map(|(_, n)| n);
        let want: &[MemoryError] = if at < 12 {
            &[MemoryError::BadHeader]
        } else if at < HEADER_LEN {
            // Another label or record: no key, or the key of that record fails.
            &[MemoryError::NoKey, MemoryError::AuthFailed]
        } else {
            &[MemoryError::AuthFailed]
        };
        assert!(r.is_err_and(|e| want.contains(&e)), "byte {at}: {r:?}");
    }
}

#[test]
fn a_header_renamed_to_another_record_opens_under_neither_key() {
    let (keys, blobs) = five();
    let mut moved = blobs[0].clone();
    moved[20..28].copy_from_slice(&1u64.to_le_bytes());
    let mut out = vec![0u8; moved.len()];
    assert_eq!(open(&keys, &moved, &mut out).map(|(_, n)| n), Err(MemoryError::AuthFailed));
}

#[test]
fn a_truncated_blob_is_refused_by_length() {
    let (keys, blobs) = five();
    let mut out = [0u8; 64];
    for len in 0..crate::OVERHEAD {
        let r = open(&keys, &blobs[0][..len], &mut out).map(|(_, n)| n);
        assert_eq!(r, Err(MemoryError::BadLength), "length {len}");
    }
}
