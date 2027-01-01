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

//! Any bytes as a disk image, after a first byte that says how to read
//! them: as they are, or given a protective MBR, a primary header with the
//! size, own LBA, usable range and array shape a tool writes, and the CRCs
//! of that header and its array, laid in blocks of 512 or 4096 bytes, so the
//! fuzzer spends its time on the partition entries. The reader never panics,
//! and what it believes holds to `check::disk`.

#![no_main]

use libfuzzer_sys::fuzz_target;
use partition_table_proofs::check::{disk, reseal};

fuzz_target!(|data: &[u8]| {
    let Some((&mode, rest)) = data.split_first() else { return };
    let mut image = rest.to_vec();
    let unit = if mode & 8 == 0 { 512 } else { 4096 };
    if mode & 1 == 1 && image.len() >= 4 * unit {
        let last = (image.len() / unit - 1) as u64;
        image[446 + 4] = 0xEE;
        image[446 + 8..446 + 12].copy_from_slice(&1u32.to_le_bytes());
        image[510] = 0x55;
        image[511] = 0xAA;
        let h = &mut image[unit..unit + 512];
        h[..8].copy_from_slice(b"EFI PART");
        h[12..16].copy_from_slice(&92u32.to_le_bytes());
        h[24..32].copy_from_slice(&1u64.to_le_bytes());
        h[40..48].copy_from_slice(&3u64.to_le_bytes());
        h[48..56].copy_from_slice(&last.to_le_bytes());
        h[72..80].copy_from_slice(&2u64.to_le_bytes());
        h[80..84].copy_from_slice(&u32::from(mode >> 1 & 3).saturating_add(1).to_le_bytes());
        h[84..88].copy_from_slice(&128u32.to_le_bytes());
        reseal(&mut image, 1, unit);
    }
    disk(&image);
});
