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

//! The direct-map entry that keeps a block of the page-table pool
//! read-only, pure over a reader so a host test runs it. Only a present
//! 2 MiB leaf that maps exactly the block is changed: a block under a
//! 1 GiB leaf or 4 KiB leaves is not guarded, and the pool refuses it.

const ADDR: u64 = 0x000F_FFFF_FFFF_F000;
const ADDR_2M: u64 = 0x000F_FFFF_FFE0_0000;
const PRESENT: u64 = 1;
const RW: u64 = 1 << 1;
const HUGE: u64 = 1 << 7;

/// The table, index and level of the entry that maps `va` from `root`:
/// the first leaf or absent entry on the walk; None when a table cannot
/// be read.
pub fn find(
    root: u64,
    va: u64,
    entry: &dyn Fn(u64, usize) -> Option<u64>,
) -> Option<(u64, usize, u8)> {
    let mut table = root & ADDR;
    for level in (1..=4u8).rev() {
        let i = (va >> (12 + 9 * (level as u64 - 1)) & 511) as usize;
        let e = entry(table, i)?;
        let leaf = level == 1 || level < 4 && e & HUGE != 0;
        if e & PRESENT == 0 || leaf {
            return Some((table, i, level));
        }
        table = e & ADDR;
    }
    None
}

/// The entry `e`, found at `level` for the block at `block`, made
/// read-only (`ro`) or writable again; None unless it is a present 2 MiB
/// leaf of that block.
pub fn guarded(e: u64, level: u8, block: u64, ro: bool) -> Option<u64> {
    let leaf = level == 2 && e & PRESENT != 0 && e & HUGE != 0 && e & ADDR_2M == block;
    leaf.then_some(if ro { e & !RW } else { e | RW })
}
