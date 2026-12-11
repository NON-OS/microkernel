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

//! The identity map with the 16 KiB granule, the one Apple cores are known
//! to take at EL2 (m1n1 runs on it): 42-bit addresses, the walk starting at
//! level 1, 32 MiB blocks. Level 1 slot 0 (the first 64 GiB, where the
//! SoC registers are) is all Device; the slot RAM lies in is Normal over
//! `[ram, normal)` and Device around it.

use core::ptr::{addr_of, addr_of_mut};

use crate::mmu;

const ENTRIES: usize = 2048;
const BLOCK: u64 = 32 << 20;
const SLOT: u64 = 64 << 30;

#[repr(C, align(16384))]
struct Tables {
    l1: [u64; ENTRIES],
    l2: [[u64; ENTRIES]; 2],
}
static mut TABLES: Tables = Tables { l1: [0; ENTRIES], l2: [[0; ENTRIES]; 2] };

/// TCR_EL2 for this map, in the layout `e2h` selects: T0SZ 22, walks
/// write-back inner shareable, TG0 16 KiB; TTBR1 walks off under E2H.
pub(super) fn tcr(e2h: bool, pa_range: u64) -> u64 {
    let common = 22 | (1 << 8) | (1 << 10) | (3 << 12) | (2 << 14);
    if e2h {
        common | (1 << 23) | (1 << 30) | (pa_range.min(5) << 32)
    } else {
        common | (1 << 31) | (1 << 23) | (pa_range.min(5) << 16)
    }
}

/// Build the map for RAM `[ram, normal)`; the level 1 table address, or
/// `None` when RAM does not sit in one 64 GiB slot past the first below
/// 4 TiB, on 32 MiB blocks.
pub(super) fn build(ram: u64, normal: u64) -> Option<u64> {
    let slot = ram / SLOT;
    let aligned = ram.is_multiple_of(BLOCK) && normal.is_multiple_of(BLOCK);
    if !aligned || slot == 0 || slot >= 64 || (normal - 1) / SLOT != slot {
        return None;
    }
    // SAFETY: only the booting core touches the tables, before they are live.
    let t = unsafe { &mut *addr_of_mut!(TABLES) };
    let l2 = addr_of!(t.l2) as u64;
    let at = |i: usize| l2 + (i * ENTRIES * 8) as u64;
    t.l1.fill(0);
    for (i, e) in t.l2[0].iter_mut().enumerate() {
        *e = mmu::block(i as u64 * BLOCK, false);
    }
    for (i, e) in t.l2[1].iter_mut().enumerate() {
        let pa = slot * SLOT + i as u64 * BLOCK;
        *e = mmu::block(pa, pa >= ram && pa + BLOCK <= normal);
    }
    t.l1[0] = mmu::table(at(0));
    t.l1[slot as usize] = mmu::table(at(1));
    let at = addr_of!(TABLES) as u64;
    crate::cpu::invalidate(at, at + core::mem::size_of::<Tables>() as u64);
    Some(addr_of!(t.l1) as u64)
}
