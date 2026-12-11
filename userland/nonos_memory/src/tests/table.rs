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
//! The key table sealed to the machine and opened again.

use alloc::vec;

use super::fixtures::{five, PROJECT_A, PROJECT_B};
use crate::encode::{decode, encode};
use crate::{open, open_table, seal_table, MemoryError, RecordId};

pub const ROOT: [u8; 32] = [0x5a; 32];
pub const NONCE: [u8; 12] = [0x33; 12];

#[test]
fn a_reopened_table_opens_every_record() {
    let (keys, blobs) = five();
    let sealed = seal_table(&keys, 1, &ROOT, &NONCE).expect("seals");
    let back = open_table(&ROOT, &sealed, 1).expect("opens under the same root").keys;
    assert_eq!(back.len(), 5);
    let mut out = vec![0u8; 64];
    for blob in &blobs {
        assert!(open(&back, blob, &mut out).is_ok());
    }
}

#[test]
fn a_forgotten_key_is_not_in_the_table_sealed_after() {
    let (mut keys, blobs) = five();
    keys.forget(PROJECT_A, RecordId(1));
    keys.forget_label(PROJECT_B);
    let sealed = seal_table(&keys, 1, &ROOT, &NONCE).expect("seals");
    let back = open_table(&ROOT, &sealed, 1).expect("opens").keys;
    assert_eq!(back.len(), 2);
    let mut out = vec![0u8; 64];
    for i in [1, 3, 4] {
        assert_eq!(open(&back, &blobs[i], &mut out).map(|(_, n)| n), Err(MemoryError::NoKey));
    }
    for i in [0, 2] {
        assert!(open(&back, &blobs[i], &mut out).is_ok());
    }
}

#[test]
fn the_table_opens_under_no_other_root() {
    let (keys, _) = five();
    let sealed = seal_table(&keys, 1, &ROOT, &NONCE).expect("seals");
    let other = [0x5b; 32];
    assert!(matches!(open_table(&other, &sealed, 1), Err(MemoryError::Vault(_))));
}

#[test]
fn no_key_appears_in_the_sealed_table() {
    let (keys, _) = five();
    let sealed = seal_table(&keys, 1, &ROOT, &NONCE).expect("seals");
    for key in keys.each_key() {
        assert!(!sealed.windows(32).any(|w| w == key));
    }
}

#[test]
fn the_encoding_is_one_per_table() {
    let (keys, _) = five();
    let bytes = encode(&keys, 7);
    assert_eq!(bytes.len(), 24 + 48 * 5);
    let (back, generation) = decode(&bytes).expect("decodes");
    assert_eq!(generation, 7);
    assert_eq!(encode(&back, 7), bytes);
}

#[test]
fn an_empty_table_seals_and_opens() {
    let keys = crate::KeyTable::new();
    let sealed = seal_table(&keys, 1, &ROOT, &NONCE).expect("seals");
    assert!(open_table(&ROOT, &sealed, 1).expect("opens").keys.is_empty());
}
