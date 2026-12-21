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

//! The FADT decoder: the fields at their offsets in a whole table, and none
//! read past the length a short table declares.

use super::build::{le16, le32, table};
use crate::arch::x86_64::acpi::hw::fadt_decode::decode_fadt;
use crate::check;

/// A FADT of 276 bytes whose every byte past the header is its own place,
/// with SCI 9 and the hardware-reduced flag, sealed to sum to zero.
fn whole() -> alloc::vec::Vec<u8> {
    let mut body: alloc::vec::Vec<u8> = (36..276u32).map(|i| i as u8).collect();
    body[46 - 36..48 - 36].copy_from_slice(&le16(9));
    body[112 - 36..116 - 36].copy_from_slice(&le32(1 << 20));
    let mut t = table(b"FACP", &body);
    t[8] = 6;
    let sum = t.iter().fold(0u8, |a, b| a.wrapping_add(*b));
    t[9] = t[9].wrapping_sub(sum);
    t
}

#[test]
fn a_whole_fadt_gives_the_fields_at_their_offsets() {
    let t = whole();
    check::all(&t);
    let f = decode_fadt(&t).unwrap();
    assert!(f.checksum_ok && f.is_hw_reduced());
    assert_eq!((f.sci_int, f.revision, f.length), (9, 6, 276));
}

#[test]
fn a_short_fadt_reads_nothing_past_its_length() {
    let mut t = whole();
    t[4..8].copy_from_slice(&le32(112));
    check::all(&t);
    let f = decode_fadt(&t).unwrap();
    assert_eq!((f.sci_int, f.flags, f.reset_value), (9, 0, 0), "flags at 112 run past 112");
    assert_eq!(f.sleep_control.address, 0);
}
