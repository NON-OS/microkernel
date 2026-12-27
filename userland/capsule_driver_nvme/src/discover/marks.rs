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

//! Where a disk shows it carries NONOS: the package store header and the disk
//! plan, each starting with its magic at a fixed byte, as the kernel lays them
//! out in 512-byte sectors (store at sector 256, plan at sector 245 760). A
//! namespace of 4096-byte blocks holds the same bytes in fewer blocks.

pub const STORE_BYTE: u64 = 256 * 512;
pub const STORE_MAGIC: &[u8; 8] = b"NONOSTR1";
pub const PLAN_BYTE: u64 = 245_760 * 512;
pub const PLAN_MAGIC: &[u8; 8] = b"NONOSDP1";

/// The block of a namespace of `capacity` blocks of `lba_size` bytes that
/// holds byte `at`, and where in the block it is; None past the end.
pub fn spot(at: u64, lba_size: u32, capacity: u64) -> Option<(u64, usize)> {
    let size = u64::from(lba_size);
    if size == 0 {
        return None;
    }
    let lba = at / size;
    (lba < capacity).then(|| (lba, (at % size) as usize))
}

/// Whether `block` holds `magic` at `off`.
pub fn marked(block: &[u8], off: usize, magic: &[u8; 8]) -> bool {
    block.get(off..off + magic.len()) == Some(&magic[..])
}
