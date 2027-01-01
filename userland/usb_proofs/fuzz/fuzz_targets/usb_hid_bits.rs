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
//! Any bytes as a report body and a field of it, read by the bit reader of
//! the HID driver as it ships (`hid/report/read.rs`) and held to a model
//! that reads the bytes under the field as one little-endian word: a field
//! of 1 to 32 bits is read exactly when it ends inside the body, and is the
//! model's bits, sign extended when its range goes below zero; a field the
//! layout does not have is never set; a report splits off its ID only when
//! the interface numbers them; and a run of slots, as the report walk
//! places them inside its 2048-bit bound, holds a value exactly when one of
//! them reads it, with no answer when the last slot runs past the body.

#![no_main]

use libfuzzer_sys::fuzz_target;
use usb_proofs::descriptors::report::NONE;
use usb_proofs::hid::report::read::{bits, flag, holds, split, value};

/// The bound the report walk keeps every field inside (USUAL_REPORT_BITS in
/// hid_decode/src/report/limits.rs).
const REPORT_BITS: usize = 2048;

/// The model: the bytes under the field as one word, shifted and masked.
fn model(body: &[u8], at: usize, size: usize) -> Option<u32> {
    if !(1..=32).contains(&size) || at + size > body.len() * 8 {
        return None;
    }
    let mut word = [0u8; 8];
    let from = at / 8;
    let to = ((at + size + 7) / 8).min(body.len());
    word[..to - from].copy_from_slice(&body[from..to]);
    let w = u64::from_le_bytes(word) >> (at % 8);
    Some((w & ((1u64 << size) - 1)) as u32)
}

fn signed(raw: u32, size: usize, min: i64) -> i64 {
    if min >= 0 || raw >> (size - 1) & 1 == 0 {
        i64::from(raw)
    } else {
        i64::from(raw) - (1i64 << size)
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((k, body)) = data.split_first_chunk::<8>() else { return };
    let at = u16::from_le_bytes([k[0], k[1]]);
    let (size, count) = (k[2], k[3]);
    let min = if k[4] & 1 != 0 { -1 } else { 0 };
    let v = i64::from(i32::from_le_bytes([k[4], k[5], k[6], k[7]]) >> 1);
    let want = model(body, usize::from(at), usize::from(size));
    assert_eq!(bits(body, at, size), want);
    let read = value(body, at, size, min);
    assert_eq!(read, want.map(|w| signed(w, usize::from(size), min)));
    if at == NONE {
        assert_eq!(flag(body, at), Some(false));
    } else {
        assert_eq!(flag(body, at), model(body, usize::from(at), 1).map(|b| b != 0));
    }
    let ids = k[0] & 1 != 0;
    match split(ids, body) {
        Some((id, rest)) if ids => assert_eq!((Some(&id), rest), (body.first(), &body[1..])),
        Some((id, rest)) => assert_eq!((id, rest), (0, body)),
        None => assert!(ids && body.is_empty()),
    }
    let (start, size, count) =
        (usize::from(at) % REPORT_BITS, usize::from(size), usize::from(count));
    if size == 0 || start + size * count > REPORT_BITS {
        return;
    }
    let slots: Option<Vec<i64>> = (0..count)
        .map(|i| model(body, start + i * size, size).map(|w| signed(w, size, min)))
        .collect();
    let got = holds(body, start as u16, size as u8, count as u8, min, v);
    assert_eq!(got, slots.map(|s| s.contains(&v)));
});
