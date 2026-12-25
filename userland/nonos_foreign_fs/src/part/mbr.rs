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

//! The four primary entries of an MBR. A sector whose entries do not look
//! like a table (a status byte other than 0 or 0x80, or an extent past the
//! drive) is taken for no table at all: a FAT volume formatted whole also
//! ends in 0x55AA, and its boot code sits where the entries would.
//! Extended partitions are not followed.

use alloc::vec::Vec;

use super::{Kind, Partition};

pub(super) fn entries(lba0: &[u8; 512], drive: u64) -> Vec<Partition> {
    let mut out = Vec::new();
    for i in 0..4 {
        let e = &lba0[446 + i * 16..446 + (i + 1) * 16];
        let first = u32::from_le_bytes([e[8], e[9], e[10], e[11]]) as u64;
        let sectors = u32::from_le_bytes([e[12], e[13], e[14], e[15]]) as u64;
        if e[0] != 0 && e[0] != 0x80 {
            return Vec::new();
        }
        if e[4] == 0 || sectors == 0 {
            continue;
        }
        if first == 0 || first + sectors > drive {
            return Vec::new();
        }
        out.push(Partition { index: i as u32, first, sectors, kind: Kind::Mbr(e[4]) });
    }
    out
}

/// Whether the four entries are shaped as a table's and one of them, of a
/// type set and a length, runs past `drive`.
pub(super) fn past_end(lba0: &[u8; 512], drive: u64) -> bool {
    let entry = |i: usize| &lba0[446 + i * 16..446 + (i + 1) * 16];
    if (0..4).any(|i| !matches!(entry(i)[0], 0 | 0x80)) {
        return false;
    }
    (0..4).any(|i| {
        let e = entry(i);
        let first = u32::from_le_bytes([e[8], e[9], e[10], e[11]]) as u64;
        let sectors = u32::from_le_bytes([e[12], e[13], e[14], e[15]]) as u64;
        e[4] != 0 && sectors != 0 && first + sectors > drive
    })
}
