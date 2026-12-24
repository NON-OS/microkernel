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

//! Any bytes as the first two sectors, the last sector and the entry array of
//! a disk, through the kernel's GPT reader (`src/hardware/block_device/gpt`),
//! mounted here by path as the kernel builds it, all but the device read. It
//! never panics. A table it believes names partitions inside the usable range
//! of its header, none overlapping, and the array it asks for is the one the
//! header names. The first byte picks a protective MBR and a primary header
//! written well formed, CRCs included, so mutations reach the array behind
//! them as well as the checks in front.

#![no_main]

extern crate alloc;

#[path = "../../../../src/hardware/block_device/gpt/array.rs"]
mod array;
#[path = "../../../../src/hardware/block_device/gpt/boot.rs"]
mod boot;
#[path = "../../../../src/hardware/block_device/gpt/bytes.rs"]
mod bytes;
#[path = "../../../../src/hardware/block_device/gpt/choose.rs"]
mod choose;
#[path = "../../../../src/hardware/block_device/gpt/crc32.rs"]
mod crc32;
#[path = "../../../../src/hardware/block_device/gpt/entry.rs"]
mod entry;
#[path = "../../../../src/hardware/block_device/gpt/fields.rs"]
mod fields;
#[path = "../../../../src/hardware/block_device/gpt/fixed.rs"]
mod fixed;
#[path = "../../../../src/hardware/block_device/gpt/header.rs"]
mod header;
#[path = "../../../../src/hardware/block_device/gpt/layout.rs"]
mod layout;
#[path = "../../../../src/hardware/block_device/gpt/mbr.rs"]
mod mbr;
#[path = "../../../../src/hardware/block_device/gpt/places.rs"]
mod places;
#[path = "../../../../src/hardware/block_device/gpt/table.rs"]
mod table;
#[path = "../../../../src/hardware/block_device/gpt/which.rs"]
mod which;

use choose::{choose, Table};
use crc32::crc32;
use libfuzzer_sys::fuzz_target;

const S: usize = 512;
const SECTORS: u64 = 4096;

fn put(b: &mut [u8], at: usize, v: &[u8]) {
    b[at..at + v.len()].copy_from_slice(v);
}

/// A protective MBR at `mbr` and a primary header at `first` naming `array`.
fn shape(mode: u8, mbr: &mut [u8], first: &mut [u8], array: &[u8]) {
    if mode & 1 != 0 {
        put(mbr, 446 + 4, &[0xEE]);
        put(mbr, 446 + 8, &1u32.to_le_bytes());
        put(mbr, 510, &[0x55, 0xAA]);
    }
    if mode & 2 != 0 {
        let entries = (array.len() / 128).clamp(1, 128) as u32;
        let used = entries as usize * 128;
        put(first, 0, b"EFI PART");
        put(first, 12, &92u32.to_le_bytes());
        put(first, 24, &1u64.to_le_bytes());
        put(first, 40, &34u64.to_le_bytes());
        put(first, 48, &(SECTORS - 34).to_le_bytes());
        put(first, 72, &2u64.to_le_bytes());
        put(first, 80, &entries.to_le_bytes());
        put(first, 84, &128u32.to_le_bytes());
        put(first, 88, &crc32(array.get(..used).unwrap_or(array)).to_le_bytes());
        put(first, 16, &[0; 4]);
        let sum = crc32(&first[..92]);
        put(first, 16, &sum.to_le_bytes());
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((&mode, rest)) = data.split_first() else { return };
    let mut sectors = [[0u8; S]; 3];
    for (i, s) in sectors.iter_mut().enumerate() {
        s.iter_mut().zip(rest.iter().skip(i * S)).for_each(|(d, b)| *d = *b);
    }
    let array = rest.get(3 * S..).unwrap_or_default().to_vec();
    let [mut mbr, mut first, last] = sectors;
    shape(mode, &mut mbr, &mut first, &array);
    let _ = boot::boot_guid(&mbr);
    if let Some(b) = boot::booted(&mbr) {
        let _ = boot::names(&array, u32::from(mode), 128, &b);
    }
    let read = |h: &header::Header| -> Result<Vec<u8>, ()> {
        assert!(h.first_usable <= h.last_usable && h.last_usable < SECTORS);
        Ok(array.clone())
    };
    let Ok(table) = choose((&mbr, &first, &last), SECTORS, read) else { return };
    if let Table::Named(found, _) = &table {
        let mut spans: Vec<(u64, u64)> = found.iter().map(|e| (e.first, e.last)).collect();
        assert!(spans.iter().all(|&(a, b)| a <= b && b < SECTORS), "a partition off the disk");
        spans.sort_unstable();
        assert!(spans.windows(2).all(|w| w[1].0 > w[0].1), "two partitions share a sector");
    }
    let _ = layout::layout(table);
});
