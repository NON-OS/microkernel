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
//! Forgetting: once its key is erased, a record opens under no key left.

use alloc::vec;

use super::fixtures::{five, PROJECT_A, PROJECT_B};
use crate::{open, KeyTable, MemoryError, RecordId, HEADER_LEN};
use nonos_seal::NONCE_LEN;

/// True when no key the table still holds opens `blob`: each is tried
/// straight on the AEAD, not through the table lookup.
fn opens_under_no_kept_key(keys: &KeyTable, blob: &[u8]) -> bool {
    let nonce: [u8; NONCE_LEN] = blob[HEADER_LEN..HEADER_LEN + NONCE_LEN].try_into().unwrap();
    let mut out = vec![0u8; blob.len()];
    keys.each_key().all(|k| {
        let r = nonos_seal::open(
            k,
            &nonce,
            &blob[..HEADER_LEN],
            &blob[HEADER_LEN + NONCE_LEN..],
            &mut out,
        );
        r.is_err()
    })
}

#[test]
fn a_forgotten_record_opens_under_no_key_left() {
    let (mut keys, blobs) = five();
    assert!(keys.forget(PROJECT_A, RecordId(1)));
    assert!(!keys.forget(PROJECT_A, RecordId(1)), "a key is forgotten once");
    let mut out = vec![0u8; 64];
    assert_eq!(open(&keys, &blobs[1], &mut out).map(|(_, n)| n), Err(MemoryError::NoKey));
    assert!(opens_under_no_kept_key(&keys, &blobs[1]));
    for i in [0, 2, 3, 4] {
        assert!(open(&keys, &blobs[i], &mut out).is_ok(), "record {i} is kept");
    }
    assert_eq!(keys.len(), 4);
}

#[test]
fn a_forgotten_label_takes_every_record_of_it_and_none_other() {
    let (mut keys, blobs) = five();
    assert_eq!(keys.forget_label(PROJECT_A), 3);
    assert_eq!(keys.forget_label(PROJECT_A), 0);
    let mut out = vec![0u8; 64];
    for blob in &blobs[..3] {
        assert_eq!(open(&keys, blob, &mut out).map(|(_, n)| n), Err(MemoryError::NoKey));
        assert!(opens_under_no_kept_key(&keys, blob));
    }
    for blob in &blobs[3..] {
        assert!(open(&keys, blob, &mut out).is_ok());
    }
    assert_eq!(keys.len(), 2);
}

#[test]
fn forgetting_every_record_of_a_label_drops_its_partition() {
    let (mut keys, _) = five();
    for r in 3..5 {
        assert!(keys.forget(PROJECT_B, RecordId(r)));
    }
    assert_eq!(keys.forget_label(PROJECT_B), 0);
    assert_eq!(keys.len(), 3);
}

#[test]
fn forgetting_changes_no_byte_of_a_blob_on_disk() {
    let (mut keys, blobs) = five();
    let before = blobs[2].clone();
    keys.forget(PROJECT_A, RecordId(2));
    assert_eq!(blobs[2], before, "the blob is unchanged; only its key is gone");
}
