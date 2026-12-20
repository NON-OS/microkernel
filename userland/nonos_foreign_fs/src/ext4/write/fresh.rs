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

//! A new inode as the writer makes it, and the size fields it sets again
//! when a file or directory changes length.

use alloc::vec;
use alloc::vec::Vec;

const EXTENTS_FL: u32 = 0x8_0000;
/// The bytes past the first 128 a new inode says it uses, as mke2fs sets.
const EXTRA: u16 = 32;

/// A new inode: its type and mode, links, size, extent root and the
/// 512-byte sectors its blocks hold. Times are left at the epoch; the
/// writer keeps no clock.
pub(super) fn fresh(
    bytes: u32,
    mode: u16,
    links: u16,
    size: u64,
    root: &[u8; 60],
    sectors: u64,
) -> Vec<u8> {
    let mut raw = vec![0u8; bytes as usize];
    raw[0..2].copy_from_slice(&mode.to_le_bytes());
    raw[0x1A..0x1C].copy_from_slice(&links.to_le_bytes());
    raw[0x20..0x24].copy_from_slice(&EXTENTS_FL.to_le_bytes());
    raw[0x28..0x64].copy_from_slice(root);
    if bytes > 128 {
        raw[0x80..0x82].copy_from_slice(&EXTRA.to_le_bytes());
    }
    set_size(&mut raw, size, sectors);
    raw
}

/// The size of an inode and the sectors its blocks hold.
pub(super) fn set_size(raw: &mut [u8], size: u64, sectors: u64) {
    raw[0x04..0x08].copy_from_slice(&(size as u32).to_le_bytes());
    raw[0x6C..0x70].copy_from_slice(&((size >> 32) as u32).to_le_bytes());
    raw[0x1C..0x20].copy_from_slice(&(sectors as u32).to_le_bytes());
    raw[0x74..0x76].copy_from_slice(&((sectors >> 32) as u16).to_le_bytes());
}
