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

//! A disk as Windows Setup leaves it on a UEFI machine: a protective MBR,
//! both GPT copies at their places, and four partitions (EFI system,
//! Microsoft reserved, basic data, recovery), with an NTFS boot sector at
//! the start of the basic data partition. Written by hand here, sharing no
//! code with the writer, so an install over it is tried against a table
//! the writer did not make.

use super::gpt_check::crc32;
use super::mem_disk::MemDisk;
use nonos_disk::{BlockSink, SECTOR_SIZE};

pub const ESP: &str = "C12A7328-F81F-11D2-BA4B-00A0C93EC93B";
pub const MSR: &str = "E3C9E316-0B5C-4DB8-817D-F92DF00215AE";
pub const BASIC: &str = "EBD0A0A2-B9E5-4433-87C0-68B6B72699C7";
pub const RECOVERY: &str = "DE94BBA4-06D1-4D40-A16A-BFD50179D6AC";

/// The on-disk bytes of a GUID from its canonical text: the first three
/// fields little-endian, the last two as written.
pub fn guid_bytes(text: &str) -> [u8; 16] {
    let hex: String = text.chars().filter(|c| *c != '-').collect();
    let raw: Vec<u8> =
        (0..16).map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap()).collect();
    let order = [3, 2, 1, 0, 5, 4, 7, 6, 8, 9, 10, 11, 12, 13, 14, 15];
    order.map(|i| raw[i])
}

fn entry(kind: &str, unique: u8, first: u64, last: u64) -> [u8; 128] {
    let mut e = [0u8; 128];
    e[0..16].copy_from_slice(&guid_bytes(kind));
    e[16..32].fill(unique);
    e[32..40].copy_from_slice(&first.to_le_bytes());
    e[40..48].copy_from_slice(&last.to_le_bytes());
    e
}

fn header(my: u64, alt: u64, array: u64, usable: (u64, u64), array_crc: u32) -> Vec<u8> {
    let mut h = vec![0u8; SECTOR_SIZE];
    h[0..8].copy_from_slice(b"EFI PART");
    h[8..12].copy_from_slice(&0x0001_0000u32.to_le_bytes());
    h[12..16].copy_from_slice(&92u32.to_le_bytes());
    for (at, v) in [(24, my), (32, alt), (40, usable.0), (48, usable.1), (72, array)] {
        h[at..at + 8].copy_from_slice(&v.to_le_bytes());
    }
    h[56..72].fill(0xD1);
    h[80..84].copy_from_slice(&128u32.to_le_bytes());
    h[84..88].copy_from_slice(&128u32.to_le_bytes());
    h[88..92].copy_from_slice(&array_crc.to_le_bytes());
    let crc = crc32(&h[..92]);
    h[16..20].copy_from_slice(&crc.to_le_bytes());
    h
}

/// A disk of `total` sectors holding Windows, every partition a whole
/// number of MiB from 1 MiB on, as Windows Setup aligns them.
pub fn windows_disk(total: u64) -> MemDisk {
    let last = total - 1;
    let usable = (34, last - 33);
    let recovery = (usable.1 - 2048 * 16 + 1, usable.1);
    let entries = [
        entry(ESP, 1, 2048, 206_847),
        entry(MSR, 2, 206_848, 239_615),
        entry(BASIC, 3, 239_616, recovery.0 - 1),
        entry(RECOVERY, 4, recovery.0, recovery.1),
    ];
    let mut array = vec![0u8; 128 * 128];
    for (i, e) in entries.iter().enumerate() {
        array[i * 128..(i + 1) * 128].copy_from_slice(e);
    }
    let crc = crc32(&array);
    let mut disk = MemDisk::new(total);
    let mut mbr = vec![0u8; SECTOR_SIZE];
    mbr[446 + 4] = 0xEE;
    mbr[446 + 8..446 + 12].copy_from_slice(&1u32.to_le_bytes());
    mbr[446 + 12..446 + 16].copy_from_slice(&(total - 1).min(u32::MAX as u64).to_le_bytes()[..4]);
    mbr[510..512].copy_from_slice(&[0x55, 0xAA]);
    let mut ntfs = vec![0u8; SECTOR_SIZE];
    ntfs[3..11].copy_from_slice(b"NTFS    ");
    ntfs[510..512].copy_from_slice(&[0x55, 0xAA]);
    let writes: [(u64, Vec<u8>); 6] = [
        (0, mbr),
        (1, header(1, last, 2, usable, crc)),
        (2, array.clone()),
        (last - 32, array),
        (last, header(last, 1, last - 32, usable, crc)),
        (239_616, ntfs),
    ];
    for (lba, bytes) in writes {
        disk.write_at(lba, &bytes).unwrap();
    }
    disk
}
