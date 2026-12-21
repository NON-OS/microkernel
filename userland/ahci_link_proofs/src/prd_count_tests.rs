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

//! The byte count of the one PRD entry a command carries: never more than the
//! data buffer, nonzero, even and at most 4 MiB, whatever the bytes.

use crate::constants::ata::{DATA_BUF_BYTES, MAX_SECTORS, PRD_MAX_BYTES, SECTOR_SIZE};
use crate::engine::prd_count::{data_bytes, prd_dbc};
use crate::identity_hostile::{rounds, seeded, xorshift};

#[test]
fn the_data_count_never_names_more_than_the_buffer() {
    assert_eq!(data_bytes(0), None, "no sectors");
    assert_eq!(data_bytes(1), Some(512));
    assert_eq!(data_bytes(MAX_SECTORS), Some(DATA_BUF_BYTES as u32), "a full buffer");
    assert_eq!(data_bytes(MAX_SECTORS + 1), None, "one sector past the buffer");
    assert_eq!(data_bytes(u32::MAX), None);
    assert_eq!(data_bytes(u32::MAX / SECTOR_SIZE as u32 + 1), None, "a count whose bytes wrap u32");
    for sectors in 0..=MAX_SECTORS + 8 {
        match data_bytes(sectors) {
            Some(b) => {
                assert!((1..=MAX_SECTORS).contains(&sectors), "{sectors} sectors built");
                assert_eq!(u64::from(b), u64::from(sectors) * SECTOR_SIZE as u64);
                assert!(u64::from(b) <= DATA_BUF_BYTES);
            }
            None => assert!(sectors == 0 || sectors > MAX_SECTORS, "{sectors} sectors refused"),
        }
    }
}

#[test]
fn a_prd_count_is_nonzero_even_and_at_most_4_mib() {
    assert_eq!(prd_dbc(0), None, "zero would wrap to a 4 MiB count with the interrupt bit");
    assert_eq!(prd_dbc(1), None, "odd");
    assert_eq!(prd_dbc(511), None, "odd");
    assert_eq!(prd_dbc(2), Some(1), "the smallest count");
    assert_eq!(prd_dbc(512), Some(511));
    assert_eq!(prd_dbc(PRD_MAX_BYTES), Some(0x3f_ffff), "the largest count");
    assert_eq!(prd_dbc(PRD_MAX_BYTES + 2), None, "past 22 bits");
    assert_eq!(prd_dbc(u32::MAX), None);
    assert_eq!(prd_dbc(u32::MAX - 1), None);
}

#[test]
fn every_prd_count_fits_the_field_whatever_the_bytes() {
    let mut s = seeded(7);
    for i in 0..rounds(200_000) {
        let bytes = match i % 3 {
            0 => xorshift(&mut s) as u32,
            1 => (xorshift(&mut s) % (u64::from(PRD_MAX_BYTES) + 8)) as u32,
            _ => (xorshift(&mut s) % 70) as u32 * SECTOR_SIZE as u32,
        };
        match prd_dbc(bytes) {
            Some(dbc) => {
                assert_eq!(dbc + 1, bytes);
                assert_eq!(dbc & 1, 1, "{bytes}: DBC bit 0 must read 1");
                assert!(dbc < 1 << 22, "{bytes}: DBC past 22 bits or the interrupt bit set");
            }
            None => assert!(bytes == 0 || bytes & 1 == 1 || bytes > PRD_MAX_BYTES, "{bytes}"),
        }
    }
    for sectors in 0..=u32::from(u16::MAX) {
        if let Some(b) = data_bytes(sectors) {
            assert!(prd_dbc(b).is_some(), "{sectors} sectors give a count the PRD refuses");
        }
    }
}
