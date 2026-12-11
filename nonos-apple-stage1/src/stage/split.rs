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

//! Split the identity map where Apple ranges begin and end. The CPU does
//! not take a block mapping that crosses a CTRR bound (m1n1 memory.c: "CPU
//! CTRR doesn't like L2 mappings crossing CTRR boundaries!"), and on M4 and
//! later the CTXR execute ranges sit inside the first gigabyte of RAM: with
//! that gigabyte one block, nothing at all runs once the MMU is on. The
//! gigabyte holding the bounds becomes 2 MiB blocks, and each 2 MiB block
//! a bound falls inside becomes 4 KiB pages, attributes kept.

use core::ptr::{addr_of, addr_of_mut};

use crate::mmu::{self, ENTRIES, GIB, SLOTS};

const BLOCK: u64 = 2 << 20;
const PAGE: u64 = 1 << 12;
/// Level 3 tables: enough for the bounds the M5 shows in three blocks.
const FINE: usize = 6;
/// The bits of a block descriptor that are not its address.
const ATTRS: u64 = 0xfff0_0000_0000_0fff;

#[repr(C, align(4096))]
struct Split {
    l2: [u64; ENTRIES],
    l3: [[u64; ENTRIES]; FINE],
}
static mut SPLIT: Split = Split { l2: [0; ENTRIES], l3: [[0; ENTRIES]; FINE] };

/// Split the gigabyte holding the first bound in `cuts` (zeros skipped)
/// in `l1`, the level 1 tables `mmu::build` filled; the 2 MiB blocks
/// made pages, or `None` when no bound is in RAM the map reaches.
pub(super) fn split(l1: &mut [[u64; ENTRIES]; SLOTS], cuts: &[u64]) -> Option<usize> {
    let first = *cuts.iter().find(|c| **c != 0)?;
    let g = first & !(GIB - 1);
    let (slot, at) = ((g / (ENTRIES as u64 * GIB)) as usize, ((g / GIB) % ENTRIES as u64) as usize);
    let entry = *l1.get(slot)?.get(at)?;
    let attrs = entry & ATTRS;
    // SAFETY: only the booting core touches the tables, before they are live.
    let t = unsafe { &mut *addr_of_mut!(SPLIT) };
    let l3_base = addr_of!(t.l3) as u64;
    for (i, e) in t.l2.iter_mut().enumerate() {
        *e = g + i as u64 * BLOCK | attrs;
    }
    let mut used = 0;
    for &cut in cuts.iter().filter(|c| **c != 0 && **c & !(GIB - 1) == g) {
        let b = ((cut - g) / BLOCK) as usize;
        if cut % BLOCK == 0 || t.l2[b] & 3 == 3 || used == FINE {
            continue;
        }
        let base = g + b as u64 * BLOCK;
        for (j, e) in t.l3[used].iter_mut().enumerate() {
            // A page descriptor: bits 1 and 0 both set.
            *e = base + j as u64 * PAGE | attrs | 3;
        }
        t.l2[b] = mmu::table(l3_base + (used * ENTRIES * 8) as u64);
        used += 1;
    }
    l1[slot][at] = mmu::table(addr_of!(t.l2) as u64);
    Some(used)
}
