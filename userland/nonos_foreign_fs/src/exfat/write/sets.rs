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

//! Entry sets as the writer makes them: a File entry, its Stream extension
//! and the File Name entries, sealed with the set checksum. A set that only
//! moves to new clusters is changed in place and sealed again; a removed
//! set has the in-use bit of every entry cleared.

use alloc::vec::Vec;

use super::super::sum;
use crate::FsError;

/// 1980-01-01 00:00 as an exFAT timestamp; the writer keeps no clock.
const STAMP: u32 = 0x0021_0000;
const ALLOCATED: u8 = 0x01;

/// A name an exFAT volume can hold: 1 to 255 units, none of the characters
/// the specification forbids, and not `.` or `..`.
pub(super) fn valid(name: &str) -> bool {
    let units = name.encode_utf16().count();
    (1..=255).contains(&units)
        && name != "."
        && name != ".."
        && !name.chars().any(|c| (c as u32) < 0x20 || "\"*/:<>?\\|".contains(c))
}

pub(super) fn seal(set: &mut [u8]) {
    let s = sum::set(set);
    set[2..4].copy_from_slice(&s.to_le_bytes());
}

/// The set naming `name`, in the order it lies on the disk.
pub(super) fn build(name: &str, hash: u16, dir: bool, first: u32, size: u64) -> Vec<u8> {
    let units: Vec<u16> = name.encode_utf16().collect();
    let names = units.len().div_ceil(15);
    let mut set = alloc::vec![0u8; 32 * (2 + names)];
    set[0] = 0x85;
    set[1] = (1 + names) as u8;
    set[4..6].copy_from_slice(&(if dir { 0x10u16 } else { 0x20 }).to_le_bytes());
    for at in [8, 12, 16] {
        set[at..at + 4].copy_from_slice(&STAMP.to_le_bytes());
    }
    let s = &mut set[32..64];
    s[0] = 0xC0;
    s[1] = if first != 0 { ALLOCATED } else { 0 };
    s[3] = units.len() as u8;
    s[4..6].copy_from_slice(&hash.to_le_bytes());
    s[8..16].copy_from_slice(&size.to_le_bytes());
    s[20..24].copy_from_slice(&first.to_le_bytes());
    s[24..32].copy_from_slice(&size.to_le_bytes());
    for (k, chunk) in units.chunks(15).enumerate() {
        let e = &mut set[64 + 32 * k..96 + 32 * k];
        e[0] = 0xC1;
        for (j, u) in chunk.iter().enumerate() {
            e[2 + 2 * j..4 + 2 * j].copy_from_slice(&u.to_le_bytes());
        }
    }
    seal(&mut set);
    set
}

/// `set` moved to `first` and `size`, a chain kept in the table, sealed again.
pub(super) fn retarget(set: &mut [u8], first: u32, size: u64) -> Result<(), FsError> {
    if set.len() < 64 || set[0] != 0x85 || set[32] != 0xC0 {
        return Err(FsError::Corrupt("entry set"));
    }
    let s = &mut set[32..64];
    s[1] = if first != 0 { ALLOCATED } else { 0 };
    s[8..16].copy_from_slice(&size.to_le_bytes());
    s[20..24].copy_from_slice(&first.to_le_bytes());
    s[24..32].copy_from_slice(&size.to_le_bytes());
    seal(set);
    Ok(())
}

/// `set` marked removed: every entry type loses its in-use bit.
pub(super) fn retire(set: &mut [u8]) {
    for e in set.chunks_exact_mut(32) {
        e[0] &= 0x7F;
    }
}
