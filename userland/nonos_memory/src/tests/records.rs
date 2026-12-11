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
//! A sealed record opens to its own bytes and header, and only so.

use alloc::vec;

use super::fixtures::{five, head, nonce, sealed, PROJECT_A, PROJECT_B};
use crate::{open, seal, KeyTable, MemoryError, HEADER_LEN, OVERHEAD};

#[test]
fn each_record_opens_to_its_text_and_header() {
    let (keys, blobs) = five();
    let texts: [&[u8]; 5] = [
        b"build of crate x passed",
        b"edit to src/main.rs",
        b"terminal: cargo test",
        b"mail draft to the printer",
        b"note: renew the lease",
    ];
    for (i, (blob, text)) in blobs.iter().zip(texts).enumerate() {
        assert_eq!(blob.len(), text.len() + OVERHEAD);
        let mut out = vec![0u8; blob.len()];
        let (h, n) = open(&keys, blob, &mut out).expect("its key is kept");
        assert_eq!(&out[..n], text);
        assert_eq!(h.record.0, i as u64);
        assert_eq!(h.label, if i < 3 { PROJECT_A } else { PROJECT_B });
    }
}

#[test]
fn the_plaintext_is_not_in_the_blob() {
    let mut keys = KeyTable::new();
    let blob = sealed(&mut keys, PROJECT_A, 1, 4, b"a secret phrase repeated, a secret phrase");
    assert!(!blob.windows(6).any(|w| w == b"secret"));
}

#[test]
fn an_empty_record_seals_and_opens() {
    let mut keys = KeyTable::new();
    let blob = sealed(&mut keys, PROJECT_B, 3, 6, b"");
    let mut out = [0u8; 1];
    assert_eq!(open(&keys, &blob, &mut out).map(|(_, n)| n), Ok(0));
}

#[test]
fn a_short_output_is_refused_before_anything_is_written() {
    let mut keys = KeyTable::new();
    let _ = sealed(&mut keys, PROJECT_A, 1, 2, b"x");
    let mut out = [0xaau8; OVERHEAD + 3];
    let r = seal(&keys, head(PROJECT_A, 1), &nonce(9), b"four", &mut out);
    assert_eq!(r, Err(MemoryError::BadLength));
    assert!(out[..HEADER_LEN].iter().all(|&b| b == 0xaa));
}
