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

//! One 4 KiB page of an address space that is not running, used while the
//! manager lock is held.

use super::globals::PAGING_MANAGER;
use super::leaf_page::leaf_page;
#[cfg(not(target_arch = "x86_64"))]
use crate::arch::run_without_interrupts as without_interrupts;
#[cfg(target_arch = "x86_64")]
use crate::arch::x86_64::idt::without_interrupts;
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::types::PagePermissions;
use crate::smp::lock_responsive;

/// Run `f` on the frame mapped at the 4 KiB page `va` in `asid` and what its
/// entry grants, or on None when no 4 KiB entry maps it, with the manager
/// lock held across both the walk and `f`.
///
/// A frame an address space maps is freed only after the space is taken out
/// of the manager under this lock (cleanup_address_space_keeping), or after
/// its leaf is removed under it (unmap_page_in_asid). So while `f` runs, the
/// frame it was handed is still that page's frame, and no other CPU can free
/// or reuse it. Keep `f` short: interrupts are masked and every other user
/// of the manager waits. A frame used after the lock is dropped carries no
/// such promise: a kill can tear the space down in between.
pub fn with_page_in_asid<R>(
    asid: u32,
    va: VirtAddr,
    f: impl FnOnce(Option<(PhysAddr, PagePermissions)>) -> R,
) -> R {
    without_interrupts(|| {
        let mgr = lock_responsive(&PAGING_MANAGER);
        f(mgr.leaf_in_asid(asid, va).map(leaf_page))
    })
}
