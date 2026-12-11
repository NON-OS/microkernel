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

//! Header::parse over any bytes. A header it takes keeps the geometry a
//! reader relies on: regions aligned, in order and apart, the image ending
//! where the data does, and one group for every 2048 chunks. Unless the
//! the low three bits of first byte are all set, the magic, version and fixed
//! sizes are stamped over the input, so the region fields are what varies.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_pkg_drive::layout::{
    groups, ALIGN, CHUNK_BYTES, DIGEST_BYTES, DOMAIN, DOMAIN_AT, GROUP_CHUNKS, HEADER_BYTES, MAGIC, SERIAL_AT,
};
use nonos_pkg_drive::Header;

fn stamped(data: &[u8]) -> Vec<u8> {
    let mut b = data.to_vec();
    b.resize(b.len().max(HEADER_BYTES), 0);
    b[..8].copy_from_slice(&MAGIC);
    b[8..12].copy_from_slice(&1u32.to_le_bytes());
    b[12..16].copy_from_slice(&(1 + u32::from(data.first().is_some_and(|x| x & 8 != 0))).to_le_bytes());
    b[16..20].copy_from_slice(&(CHUNK_BYTES as u32).to_le_bytes());
    b[20..24].copy_from_slice(&(GROUP_CHUNKS as u32).to_le_bytes());
    b[DOMAIN_AT..DOMAIN_AT + 16].copy_from_slice(&DOMAIN);
    b[SERIAL_AT + 8..256].fill(0);
    b
}

fuzz_target!(|input: &[u8]| {
    let raw = input.first().is_some_and(|x| x & 7 == 7);
    let data = if raw { input.to_vec() } else { stamped(input) };
    let data = &data[..];
    let Ok(h) = Header::parse(data) else { return };
    assert!(data.len() >= HEADER_BYTES);
    for off in [h.table_off, h.groups_off, h.digests_off, h.data_off] {
        assert_eq!(off % ALIGN, 0);
    }
    assert!(h.table_off >= HEADER_BYTES as u64);
    assert!(h.table_off + h.table_bytes <= h.groups_off);
    assert!(h.groups_off + h.groups * DIGEST_BYTES as u64 <= h.digests_off);
    assert!(h.digests_off + h.chunks() * DIGEST_BYTES as u64 <= h.data_off);
    assert_eq!(h.data_off + h.data_bytes, h.image_bytes);
    assert_eq!(h.groups, groups(h.chunks()));
    assert!(h.fits(h.image_bytes) && (h.image_bytes == 0 || !h.fits(h.image_bytes - 1)));
});
