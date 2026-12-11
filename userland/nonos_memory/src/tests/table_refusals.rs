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
//! What an opened table may not hold, and a sealed table changed or short.

use alloc::vec::Vec;

use super::fixtures::five;
use super::table::{NONCE, ROOT};
use crate::encode::{decode, encode};
use crate::{open_table, seal_table, MemoryError};

fn entry(bytes: &mut [u8], i: usize) -> &mut [u8] {
    &mut bytes[24 + 48 * i..24 + 48 * (i + 1)]
}

#[test]
fn every_changed_byte_of_a_sealed_table_is_refused() {
    let (keys, _) = five();
    let sealed = seal_table(&keys, 1, &ROOT, &NONCE).expect("seals");
    for at in 0..sealed.len() {
        let mut bad = sealed.clone();
        bad[at] ^= 0x01;
        assert!(open_table(&ROOT, &bad, 1).is_err(), "byte {at}");
    }
}

#[test]
fn a_record_out_of_order_or_repeated_is_refused() {
    let (keys, _) = five();
    let good = encode(&keys, 1);
    let mut swapped = good.clone();
    let first: Vec<u8> = entry(&mut swapped, 0).to_vec();
    let second: Vec<u8> = entry(&mut swapped, 1).to_vec();
    entry(&mut swapped, 0).copy_from_slice(&second);
    entry(&mut swapped, 1).copy_from_slice(&first);
    assert!(matches!(decode(&swapped), Err(MemoryError::BadTable)));
    let mut repeated = good.clone();
    entry(&mut repeated, 1).copy_from_slice(&first);
    assert!(matches!(decode(&repeated), Err(MemoryError::BadTable)));
}

#[test]
fn an_all_zero_key_is_refused() {
    let (keys, _) = five();
    let mut bytes = encode(&keys, 1);
    entry(&mut bytes, 2)[16..].fill(0);
    assert!(matches!(decode(&bytes), Err(MemoryError::BadTable)));
}

#[test]
fn a_count_that_does_not_match_the_length_is_refused() {
    let (keys, _) = five();
    let good = encode(&keys, 1);
    for count in [0u32, 4, 6, u32::MAX] {
        let mut bad = good.clone();
        bad[12..16].copy_from_slice(&count.to_le_bytes());
        assert!(matches!(decode(&bad), Err(MemoryError::BadTable)), "count {count}");
    }
    for len in [0, 23, 24, good.len() - 1] {
        assert!(matches!(decode(&good[..len]), Err(MemoryError::BadTable)), "length {len}");
    }
}

#[test]
fn another_magic_or_version_is_refused() {
    let (keys, _) = five();
    for at in 0..12 {
        let mut bad = encode(&keys, 1);
        bad[at] ^= 0x01;
        assert!(matches!(decode(&bad), Err(MemoryError::BadTable)), "byte {at}");
    }
}
