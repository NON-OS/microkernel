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

//! A GPT disk in memory, as a partitioning tool writes one: the protective
//! MBR, the primary header at LBA 1 with its array at LBA 2, and on request
//! the backup header in the last sector with its array just before it. Every
//! CRC is written by `check::reseal`.

use alloc::vec;
use alloc::vec::Vec;

use crate::check::reseal;

pub(super) const SECTOR: usize = 512;
pub(super) const SECTORS: u64 = 4096;
const ARRAY_SECTORS: u64 = 32;

/// A partition: its type, its first and its last sector.
pub(super) type Part = ([u8; 16], u64, u64);

pub(super) fn put32(b: &mut [u8], at: usize, v: u32) {
    b[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

pub(super) fn put64(b: &mut [u8], at: usize, v: u64) {
    b[at..at + 8].copy_from_slice(&v.to_le_bytes());
}

fn header(image: &mut [u8], lba: u64, other: u64, array: u64) {
    let h = &mut image[lba as usize * SECTOR..][..SECTOR];
    h[..8].copy_from_slice(b"EFI PART");
    put32(h, 8, 0x0001_0000);
    put32(h, 12, 92);
    put64(h, 24, lba);
    put64(h, 32, other);
    put64(h, 40, 2 + ARRAY_SECTORS);
    put64(h, 48, SECTORS - 2 - ARRAY_SECTORS);
    h[56..72].copy_from_slice(b"nonos-test-disk!");
    put64(h, 72, array);
    put32(h, 80, 128);
    put32(h, 84, 128);
}

fn array(image: &mut [u8], at: u64, parts: &[Part]) {
    for (i, (kind, first, last)) in parts.iter().enumerate() {
        let e = &mut image[at as usize * SECTOR + i * 128..][..128];
        e[..16].copy_from_slice(kind);
        e[16..32].fill(i as u8 + 1);
        put64(e, 32, *first);
        put64(e, 40, *last);
    }
}

/// A disk of `SECTORS` naming `parts`, with a backup when `backup`.
pub(super) fn disk(parts: &[Part], backup: bool) -> Vec<u8> {
    let mut image = vec![0u8; SECTORS as usize * SECTOR];
    image[446 + 4] = 0xEE;
    put32(&mut image, 446 + 8, 1);
    image[510] = 0x55;
    image[511] = 0xAA;
    header(&mut image, 1, SECTORS - 1, 2);
    array(&mut image, 2, parts);
    reseal(&mut image, 1, SECTOR);
    if backup {
        let last = SECTORS - 1;
        header(&mut image, last, 1, last - ARRAY_SECTORS);
        array(&mut image, last - ARRAY_SECTORS, parts);
        reseal(&mut image, last as usize, SECTOR);
    }
    image
}
