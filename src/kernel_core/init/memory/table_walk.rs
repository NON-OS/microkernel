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

//! Every frame of a live four-level x86_64 page-table tree, for the boot
//! to reserve: the allocator must not hand out, and zero, a table the CPU
//! is walking. Pure over a reader so a host test can run it.

extern crate alloc;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;

const ADDR: u64 = 0x000F_FFFF_FFFF_F000;
const PRESENT: u64 = 1;
/// PS in a PDPT or PD entry: it maps a page, it names no table. Reserved
/// (must be zero) in a PML4 entry, so not looked at there.
const HUGE: u64 = 1 << 7;

/// The frames of the root `root` (a CR3 value) and of every table under
/// it, sorted, read through `entry(table, index)`; None when a table
/// cannot be read. A table named twice (a recursive slot) is walked once.
pub(crate) fn table_frames(root: u64, entry: &dyn Fn(u64, usize) -> Option<u64>) -> Option<Vec<u64>> {
    let mut seen = BTreeSet::new();
    walk(root & ADDR, 4, entry, &mut seen)?;
    Some(seen.into_iter().collect())
}

fn walk(
    table: u64,
    level: u8,
    entry: &dyn Fn(u64, usize) -> Option<u64>,
    seen: &mut BTreeSet<u64>,
) -> Option<()> {
    if !seen.insert(table) || level == 1 {
        return Some(());
    }
    for i in 0..512 {
        let e = entry(table, i)?;
        if e & PRESENT == 0 || (level < 4 && e & HUGE != 0) {
            continue;
        }
        walk(e & ADDR, level - 1, entry, seen)?;
    }
    Some(())
}
