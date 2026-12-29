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

//! A GPT laid in the own blocks of a disk, 1, 2 or 4 KiB, as firmware boots
//! from a stick of such blocks, told as the same table laid in the 512-byte
//! sectors the kernel addresses: its driver serves the stick in sectors
//! (userland/capsule_driver_usb_msc/src/span). What the table owes in its
//! own blocks is held here first: the signature, a header size, its own
//! block, the header CRC, an array of the shape header.rs admits and its
//! CRC. Then each LBA is told in sectors, each partition as its whole
//! blocks, and both CRCs are written over what was held, so header.rs and
//! entry.rs read it as they read any table and hold it to their own rules.
//! Pure.

use alloc::vec::Vec;

use super::bytes::{le32, le64};
use super::crc32::crc32;
use super::header::SIGNATURE;

/// Sectors in a block of the larger sizes a table may be laid in, the
/// largest first: 4096, 2048 and 1024 bytes, those the driver serves.
pub(crate) const PER_BLOCK: [u64; 3] = [8, 4, 2];

const SECTOR: usize = 512;
const MIN_HEADER: usize = 92;
const ENTRY_MIN: usize = 128;
/// The most array held: what header.rs admits (array.rs ARRAY_MAX).
const ARRAY_MAX: u64 = 128 * 1024;

fn put64(b: &mut [u8], at: usize, v: u64) {
    b[at..at + 8].copy_from_slice(&v.to_le_bytes());
}

fn put32(b: &mut [u8], at: usize, v: u32) {
    b[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

/// Where the array of header `h`, read at block `own` of a table in blocks
/// of `per` sectors, lies in sectors, and its bytes. None when the header
/// does not hold in its own blocks.
pub(crate) fn array_at(h: &[u8], per: u64, own: u64) -> Option<(u64, usize)> {
    if h.len() < SECTOR || h.get(..8) != Some(&SIGNATURE[..]) {
        return None;
    }
    let size = le32(h, 12) as usize;
    if !(MIN_HEADER..=SECTOR).contains(&size) || le64(h, 24) != own {
        return None;
    }
    let mut copy = [0u8; SECTOR];
    copy[..size].copy_from_slice(&h[..size]);
    copy[16..20].fill(0);
    if crc32(&copy[..size]) != le32(h, 16) {
        return None;
    }
    let (entries, entry) = (le32(h, 80), le32(h, 84));
    let bytes = entries as u64 * entry as u64;
    let shaped = entry as usize >= ENTRY_MIN
        && entry.is_power_of_two()
        && entries >= 1
        && bytes <= ARRAY_MAX;
    shaped.then_some(())?;
    Some((le64(h, 72).checked_mul(per)?, bytes as usize))
}

/// The partition a loader record names on a disk of blocks of `per` sectors,
/// its start and its length, told in sectors as the table is: firmware
/// counts both in the blocks of the disk it booted from (the Hard Drive
/// node of its device path). None past what sectors can tell.
pub(crate) fn record_in_sectors(start: u64, length: u64, per: u64) -> Option<(u64, u64)> {
    Some((start.checked_mul(per)?, length.checked_mul(per)?))
}

/// A block of `per` sectors as the sector that holds its header: block 1 as
/// sector 1, any other block as its last sector, where the backup sits.
fn header_sector(block: u64, per: u64) -> Option<u64> {
    if block == 1 {
        return Some(1);
    }
    block.checked_add(1)?.checked_mul(per)?.checked_sub(1)
}

/// Header `h`, held by `array_at`, and its array `a`, told in sectors of a
/// table in blocks of `per` sectors. None when the array is not the one the
/// header names, by its CRC, or a block lies past what sectors can tell.
pub(crate) fn in_sectors(h: &[u8], a: &[u8], per: u64) -> Option<([u8; SECTOR], Vec<u8>)> {
    if crc32(a) != le32(h, 88) {
        return None;
    }
    let entry = le32(h, 84) as usize;
    let mut array = Vec::new();
    array.try_reserve_exact(a.len()).ok()?;
    array.extend_from_slice(a);
    // An indexed loop, as entry.rs reads the array.
    let mut at = 0;
    while at + entry <= array.len() {
        if array[at..at + 16].iter().any(|&b| b != 0) {
            let (first, last) = (le64(&array, at + 32), le64(&array, at + 40));
            put64(&mut array, at + 32, first.checked_mul(per)?);
            put64(&mut array, at + 40, last.checked_add(1)?.checked_mul(per)?.checked_sub(1)?);
        }
        at += entry;
    }
    let size = le32(h, 12) as usize;
    let mut out = [0u8; SECTOR];
    out[..size].copy_from_slice(&h[..size]);
    put64(&mut out, 24, header_sector(le64(h, 24), per)?);
    put64(&mut out, 32, header_sector(le64(h, 32), per)?);
    put64(&mut out, 40, le64(h, 40).checked_mul(per)?);
    put64(&mut out, 48, le64(h, 48).checked_add(1)?.checked_mul(per)?.checked_sub(1)?);
    put64(&mut out, 72, le64(h, 72).checked_mul(per)?);
    put32(&mut out, 88, crc32(&array));
    out[16..20].fill(0);
    let crc = crc32(&out[..size]);
    put32(&mut out, 16, crc);
    Some((out, array))
}
