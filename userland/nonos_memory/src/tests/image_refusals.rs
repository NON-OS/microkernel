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
//! The store image refused: changed, cut, reordered, missing a record,
//! or held by an amnesic store.

use alloc::vec::Vec;

use super::fixtures::{key, nonce, PROJECT_A};
use super::image::{table, three};
use crate::{KeyTable, MemoryError, Store};

#[test]
fn every_changed_or_cut_byte_of_an_image_is_refused() {
    let (s, _) = three();
    let image = s.image().expect("image");
    for at in (0..image.len()).filter(|at| !(12..20).contains(at)) {
        let mut bad = image.clone();
        bad[at] ^= 0x10;
        let got = Store::load(table(&s), &bad).map(|_| ());
        assert!(
            matches!(
                got,
                Err(MemoryError::BadImage | MemoryError::BadHeader | MemoryError::AuthFailed)
            ),
            "byte {at} changed gave {got:?}"
        );
    }
    for len in 0..image.len() {
        assert!(Store::load(table(&s), &image[..len]).is_err(), "cut at {len}");
    }
    let mut long = image.clone();
    long.push(0);
    assert_eq!(Store::load(table(&s), &long).map(|_| ()), Err(MemoryError::BadImage));
}

/// The image with its first two records swapped, or the first given twice.
fn moved(image: &[u8], twice: bool) -> Vec<u8> {
    let len = |at: usize| u32::from_le_bytes(image[at..at + 4].try_into().unwrap()) as usize;
    let one = 24 + 4 + len(24);
    let two = one + 4 + len(one);
    let (first, second) = (&image[24..one], &image[one..two]);
    let mut out = image[..24].to_vec();
    out.extend_from_slice(if twice { first } else { second });
    out.extend_from_slice(first);
    out.extend_from_slice(&image[two..]);
    out
}

#[test]
fn records_out_of_order_repeated_or_past_the_next_id_are_refused() {
    let (s, _) = three();
    let image = s.image().expect("image");
    let bad = Err(MemoryError::BadImage);
    assert_eq!(Store::load(table(&s), &moved(&image, false)).map(|_| ()), bad);
    assert_eq!(Store::load(table(&s), &moved(&image, true)).map(|_| ()), bad);
    let one = 24 + 4 + u32::from_le_bytes(image[24..28].try_into().unwrap()) as usize;
    let mut again = image[..one].to_vec();
    again.extend_from_slice(&image[24..]);
    again[20..24].copy_from_slice(&4u32.to_le_bytes());
    assert_eq!(Store::load(table(&s), &again).map(|_| ()), bad, "a record given twice");
    let mut early = image.clone();
    early[12..20].copy_from_slice(&2u64.to_le_bytes());
    assert_eq!(Store::load(table(&s), &early).map(|_| ()), bad);
    early[12..20].copy_from_slice(&3u64.to_le_bytes());
    assert!(Store::load(table(&s), &early).is_ok(), "the next id past every record loads");
}

#[test]
fn an_amnesic_store_or_table_never_meets_a_disk() {
    let mut s = Store::amnesic();
    _ = s.remember(PROJECT_A, b"held", key(1), &nonce(1));
    assert_eq!(s.image(), Err(MemoryError::Amnesic));
    let image = three().0.image().expect("image");
    assert_eq!(Store::load(KeyTable::amnesic(), &image).map(|_| ()), Err(MemoryError::Amnesic));
}

#[test]
fn a_record_taken_out_of_the_image_is_refused() {
    let (mut s, [_, b, _]) = three();
    let mut cut = moved(&s.image().expect("image"), true);
    let one = 24 + 4 + u32::from_le_bytes(cut[24..28].try_into().unwrap()) as usize;
    cut.drain(24..one);
    cut[20..24].copy_from_slice(&2u32.to_le_bytes());
    assert_eq!(Store::load(table(&s), &cut).map(|_| ()), Err(MemoryError::BadImage));
    let before = table(&s);
    assert!(s.forget(PROJECT_A, b));
    let image = s.image().expect("image");
    let got = Store::load(before, &image).map(|_| ());
    assert_eq!(got, Err(MemoryError::BadImage), "a table older than its image");
}
