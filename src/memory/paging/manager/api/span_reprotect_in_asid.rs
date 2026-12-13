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

//! A span of the pages of an address space given new permissions in place
//! (mapping/reprotect_in_asid.rs), with one TLB round after the last page.

#[cfg(not(target_arch = "x86_64"))]
use crate::arch::run_without_interrupts as without_interrupts;
#[cfg(target_arch = "x86_64")]
use crate::arch::x86_64::idt::without_interrupts;
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::manager::shootdown::flush_tlb_range_smp;
use crate::memory::paging::types::PagePermissions;
use crate::smp::lock_responsive;

use super::globals::{PAGING_MANAGER, PAGING_STATS};
use super::span_in_asid::page;

/// Give each of the `pages` pages from `start` in `asid` `permissions`,
/// keeping its frame and memory type, on the frame `judged(i)` names: the
/// one the caller judged page `i` on. `between(i)` runs before page `i`,
/// outside the manager lock: there the caller answers shootdowns and lets
/// interrupts in, as a long unmap does. The walk stops at the first page
/// that will not change (no present 4 KiB leaf, or another frame than the
/// one judged), so nothing after it changes either; the round runs once,
/// after the last page changed, whenever any did, and waits for every CPU
/// that runs the space. Returns how many pages, from the first, changed.
pub fn reprotect_span_in_asid(
    asid: u32,
    start: VirtAddr,
    pages: usize,
    permissions: PagePermissions,
    mut judged: impl FnMut(usize) -> PhysAddr,
    mut between: impl FnMut(usize),
) -> usize {
    let mut changed = 0;
    for i in 0..pages {
        between(i);
        let frame = judged(i);
        let done = without_interrupts(|| {
            let mut m = lock_responsive(&PAGING_MANAGER);
            m.reprotect_in_asid(asid, page(start, i), permissions, Some(frame), &PAGING_STATS)
        });
        // The round below covers what each page owes.
        if done.is_err() {
            break;
        }
        changed += 1;
    }
    if changed > 0 {
        flush_tlb_range_smp(start, pages, asid);
    }
    changed
}
