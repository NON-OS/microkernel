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

//! The metadata checksums of ext4 (metadata_csum): CRC32C as ext4 keeps it,
//! the raw remainder with no final inversion, over the superblock, each
//! group descriptor, each inode, and the tail of each extent and directory
//! block. Every formula here was matched against volumes mke2fs 1.47 made
//! (tests/ext4_csum.rs). A volume without the feature checks nothing.

use crate::le::{u16_at, u32_at};
use crate::FsError;

const RO_METADATA_CSUM: u32 = 0x400;
const INCOMPAT_CSUM_SEED: u32 = 0x2000;

/// CRC32C (Castagnoli, reflected) from `crc` over `data`, a bit at a time.
pub(super) fn crc32c(mut crc: u32, data: &[u8]) -> u32 {
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0x82F6_3B78 } else { crc >> 1 };
        }
    }
    crc
}

/// The seed of every checksum but the superblock own, or None when the
/// volume keeps none. The superblock is checked here too.
pub(super) fn superblock(sb: &[u8; 1024]) -> Result<Option<u32>, FsError> {
    if u32_at(sb, 100) & RO_METADATA_CSUM == 0 {
        return Ok(None);
    }
    if crc32c(!0, &sb[..0x3FC]) != u32_at(sb, 0x3FC) {
        return Err(FsError::Corrupt("ext4 superblock checksum"));
    }
    Ok(Some(match u32_at(sb, 96) & INCOMPAT_CSUM_SEED {
        0 => crc32c(!0, &sb[0x68..0x78]),
        _ => u32_at(sb, 0x270),
    }))
}

/// The checksum of group descriptor `group`, its own field at 0x1E taken
/// as zero.
pub(super) fn desc_sum(seed: u32, group: u32, d: &[u8]) -> u16 {
    let c = crc32c(crc32c(crc32c(seed, &group.to_le_bytes()), &d[..0x1E]), &[0, 0]);
    crc32c(c, &d[0x20..]) as u16
}

pub(super) fn desc(seed: u32, group: u32, d: &[u8]) -> Result<(), FsError> {
    match desc_sum(seed, group, d) == u16_at(d, 0x1E) {
        true => Ok(()),
        false => Err(FsError::Corrupt("ext4 group descriptor checksum")),
    }
}

/// The seed of the blocks inode `ino` owns, from its number and generation.
pub(super) fn inode_seed(seed: u32, ino: u32, raw: &[u8]) -> u32 {
    crc32c(crc32c(seed, &ino.to_le_bytes()), &raw[0x64..0x68])
}

/// The checksum of an inode, its halves at 0x7C and, past 128 bytes,
/// 0x82 taken as zero; 16 bits of it when the inode keeps only the low half.
pub(super) fn inode_sum(iseed: u32, raw: &[u8]) -> u32 {
    let c = crc32c(crc32c(iseed, &raw[..0x7C]), &[0, 0]);
    if wide(raw) {
        let c = crc32c(c, &raw[0x7E..0x82]);
        crc32c(crc32c(c, &[0, 0]), &raw[0x84..])
    } else {
        crc32c(c, &raw[0x7E..]) & 0xFFFF
    }
}

/// Whether the inode keeps the high half of its checksum (at 0x82).
pub(super) fn wide(raw: &[u8]) -> bool {
    raw.len() > 128 && u16_at(raw, 0x80) >= 4
}

pub(super) fn inode(iseed: u32, raw: &[u8]) -> Result<(), FsError> {
    let hi = if wide(raw) { (u16_at(raw, 0x82) as u32) << 16 } else { 0 };
    match inode_sum(iseed, raw) == u16_at(raw, 0x7C) as u32 | hi {
        true => Ok(()),
        false => Err(FsError::Corrupt("ext4 inode checksum")),
    }
}

/// A block whose bytes before `covered` sum to the checksum kept at `at`.
pub(super) fn tail(
    iseed: u32,
    block: &[u8],
    covered: usize,
    at: usize,
    what: &'static str,
) -> Result<(), FsError> {
    match at + 4 <= block.len() && crc32c(iseed, &block[..covered]) == u32_at(block, at) {
        true => Ok(()),
        false => Err(FsError::Corrupt(what)),
    }
}
