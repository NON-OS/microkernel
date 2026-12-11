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
//! Keys, nonces and a table with records under two labels.

use alloc::vec;
use alloc::vec::Vec;

use crate::{seal, Header, KeyTable, Label, RecordId, OVERHEAD};

pub const PROJECT_A: Label = Label(7);
pub const PROJECT_B: Label = Label(9);

/// A distinct nonzero key or nonce for each seed, as a TPM would hand out.
pub fn key(seed: u8) -> [u8; 32] {
    core::array::from_fn(|i| seed.wrapping_mul(31).wrapping_add(i as u8) | 1)
}

pub fn nonce(seed: u8) -> [u8; 12] {
    core::array::from_fn(|i| seed.wrapping_add(i as u8 * 3) | 0x80)
}

pub fn head(label: Label, record: u64) -> Header {
    Header { label, record: RecordId(record) }
}

/// Seals `text` as `record` of `label`, giving it key `seed` first.
pub fn sealed(keys: &mut KeyTable, label: Label, record: u64, seed: u8, text: &[u8]) -> Vec<u8> {
    let h = head(label, record);
    assert_eq!(keys.insert(label, h.record, key(seed)), Ok(()));
    let mut out = vec![0u8; text.len() + OVERHEAD];
    let n = seal(keys, h, &nonce(seed), text, &mut out).expect("a record with a key seals");
    out.truncate(n);
    out
}

/// Three records of project A and two of project B.
pub fn five() -> (KeyTable, Vec<Vec<u8>>) {
    let mut keys = KeyTable::new();
    let texts: [(Label, &[u8]); 5] = [
        (PROJECT_A, b"build of crate x passed"),
        (PROJECT_A, b"edit to src/main.rs"),
        (PROJECT_A, b"terminal: cargo test"),
        (PROJECT_B, b"mail draft to the printer"),
        (PROJECT_B, b"note: renew the lease"),
    ];
    let blobs = texts
        .iter()
        .enumerate()
        .map(|(i, (label, text))| sealed(&mut keys, *label, i as u64, i as u8 + 1, text))
        .collect();
    (keys, blobs)
}
