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

//! A GPT: the header at sector 1, sealed by its CRC, and the entry array it
//! names, sealed by another. A primary header that fails its checks gives
//! way to the backup at the last sector, as firmware does; an entry outside
//! the sectors the header calls usable fails the whole table.

use alloc::vec;
use alloc::vec::Vec;

use super::crc32::crc32;
use super::{Kind, Partition};
use crate::{read_at, FsError, Sectors, SECTOR};

const SIGNATURE: &[u8; 8] = b"EFI PART";
/// 128 entries of 128 bytes is the usual array; a megabyte is far past any.
const MOST_ARRAY: u64 = 1 << 20;

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn u64_at(b: &[u8], at: usize) -> u64 {
    u32_at(b, at) as u64 | (u32_at(b, at + 4) as u64) << 32
}

pub(super) fn partitions<S: Sectors>(dev: &mut S) -> Result<Vec<Partition>, FsError> {
    match table(dev, 1) {
        Ok(p) => Ok(p),
        Err(e) => match dev.count().checked_sub(1) {
            Some(last) if last > 1 => table(dev, last).map_err(|_| e),
            _ => Err(e),
        },
    }
}

fn bad(what: &'static str) -> FsError {
    FsError::Corrupt(what)
}

fn table<S: Sectors>(dev: &mut S, at: u64) -> Result<Vec<Partition>, FsError> {
    let mut h = [0u8; SECTOR];
    dev.read(at, &mut h)?;
    if &h[..8] != SIGNATURE {
        return Err(bad("no GPT header"));
    }
    let size = u32_at(&h, 12) as usize;
    if !(92..=SECTOR).contains(&size) {
        return Err(bad("GPT header size"));
    }
    let mut sealed = h;
    sealed[16..20].fill(0);
    if crc32(&sealed[..size]) != u32_at(&h, 16) {
        return Err(bad("GPT header checksum"));
    }
    if u64_at(&h, 24) != at {
        return Err(bad("GPT header in the wrong place"));
    }
    let (first_usable, last_usable) = (u64_at(&h, 40), u64_at(&h, 48));
    if first_usable > last_usable || last_usable >= dev.count() {
        return Err(bad("GPT usable sectors"));
    }
    let (count, esize) = (u32_at(&h, 80) as u64, u32_at(&h, 84) as u64);
    if esize < 128 || !esize.is_power_of_two() || count * esize > MOST_ARRAY {
        return Err(bad("GPT entry array"));
    }
    let mut array = vec![0u8; (count * esize) as usize];
    let start = u64_at(&h, 72).checked_mul(SECTOR as u64).ok_or(bad("GPT entry array"))?;
    read_at(dev, start, &mut array)?;
    if crc32(&array) != u32_at(&h, 88) {
        return Err(bad("GPT entries checksum"));
    }
    let mut out = Vec::new();
    for (i, e) in array.chunks_exact(esize as usize).enumerate() {
        let mut kind = [0u8; 16];
        kind.copy_from_slice(&e[..16]);
        if kind == [0; 16] {
            continue;
        }
        let (first, last) = (u64_at(e, 32), u64_at(e, 40));
        if first > last || first < first_usable || last > last_usable {
            return Err(bad("GPT entry outside the usable sectors"));
        }
        let sectors = last - first + 1;
        out.push(Partition { index: i as u32, first, sectors, kind: Kind::Gpt(kind) });
    }
    Ok(out)
}
