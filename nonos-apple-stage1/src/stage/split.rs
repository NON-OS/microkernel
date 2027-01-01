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

use super::split_plan::{plan, Plan, BLOCK, FINE};
use crate::fbcon::Console;
use crate::mmu::{self, ENTRIES, GIB, SLOTS};

const PAGE: u64 = 1 << 12;
/// The bits of a block descriptor that are not its address.
const ATTRS: u64 = 0xfff0_0000_0000_0fff;

#[repr(C, align(4096))]
struct Split {
    l2: [u64; ENTRIES],
    l3: [[u64; ENTRIES]; FINE],
}
static mut SPLIT: Split = Split { l2: [0; ENTRIES], l3: [[0; ENTRIES]; FINE] };

/// Split `l1`, the level 1 tables `mmu::build` filled, at the range bounds of
/// this core, and say how many bounds are still inside a block, since the
/// MMU may not come on over one.
pub(super) fn split(con: &mut Option<Console>, l1: &mut [[u64; ENTRIES]; SLOTS]) {
    let Some(p) = super::ctxr::cuts().and_then(|cuts| plan(&cuts)) else { return };
    cut(l1, &p);
    if let Some(c) = con.as_mut().filter(|_| p.left > 0) {
        c.dec(p.left as u64);
        c.write(b" range bounds are left inside a block of the map\n");
    }
}

/// Make the gigabyte of `p` 2 MiB blocks, and each block `p` names pages.
fn cut(l1: &mut [[u64; ENTRIES]; SLOTS], p: &Plan) {
    let (slot, at) = ((p.gib / GIB) as usize / ENTRIES, (p.gib / GIB) as usize % ENTRIES);
    let Some(entry) = l1.get_mut(slot).map(|l| &mut l[at]) else { return };
    let attrs = *entry & ATTRS;
    // SAFETY: only the booting core touches the tables, before they are live.
    let t = unsafe { &mut *addr_of_mut!(SPLIT) };
    let l3_base = addr_of!(t.l3) as u64;
    for (i, e) in t.l2.iter_mut().enumerate() {
        *e = p.gib + i as u64 * BLOCK | attrs;
    }
    for (n, (&base, l3)) in p.blocks[..p.count].iter().zip(&mut t.l3).enumerate() {
        for (j, e) in l3.iter_mut().enumerate() {
            // A page descriptor: bits 1 and 0 both set.
            *e = base + j as u64 * PAGE | attrs | 3;
        }
        t.l2[((base - p.gib) / BLOCK) as usize] = mmu::table(l3_base + (n * ENTRIES * 8) as u64);
    }
    *entry = mmu::table(addr_of!(t.l2) as u64);
}
