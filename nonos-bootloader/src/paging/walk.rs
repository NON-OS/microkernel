// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! What a virtual address reaches through a set of page tables, read entry by
//! entry as the CPU does. Pure: the reader comes in, so the host proofs run
//! this file over tables of their own.

use super::constants::{ADDR_MASK_4K, PAGE_TABLE_ENTRIES, PTE_NX, PTE_P, PTE_PS, PTE_RW};

/// The page an address lands in, and what every level together allows there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reached {
    pub phys: u64,
    pub writable: bool,
    pub runs: bool,
}

/// `entry(table, index)` reads one entry of the table at a physical address.
/// None where a level is absent, or claims a large page no level 4 has.
pub fn walk(entry: &impl Fn(u64, usize) -> u64, root: u64, virt: u64) -> Option<Reached> {
    let (mut table, mut writable, mut runs) = (root, true, true);
    for shift in [39u32, 30, 21, 12] {
        let e = entry(table, (virt >> shift) as usize & (PAGE_TABLE_ENTRIES - 1));
        if e & PTE_P == 0 {
            return None;
        }
        writable &= e & PTE_RW != 0;
        runs &= e & PTE_NX == 0;
        let inside = (1u64 << shift) - 1;
        if shift == 12 || e & PTE_PS != 0 {
            let phys = (e & ADDR_MASK_4K & !inside) | (virt & inside);
            return (shift != 39).then_some(Reached { phys, writable, runs });
        }
        table = e & ADDR_MASK_4K;
    }
    None
}
