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

//! Address space removal: `take_address_space` pulls an ASID and its
//! mapping records from the manager and directory, and `free_taken` tears
//! down the user half and frees the root outside the manager lock.

use super::super::core::PagingManager;
use super::super::directory;
use super::teardown::teardown_user_half;
use crate::memory::addr::PhysAddr;
use crate::memory::frame_alloc;
use crate::memory::paging::constants::KERNEL_ASID;
use crate::memory::paging::error::{PagingError, PagingResult};

impl PagingManager {
    /// Take `asid` out of the table: from here no CPU can switch to it or map
    /// into it, so its tables are this caller alone (`free_taken`).
    pub(in crate::memory::paging::manager) fn take_address_space(
        &mut self,
        asid: u32,
    ) -> PagingResult<Option<PhysAddr>> {
        if asid == KERNEL_ASID {
            return Err(PagingError::KernelSpaceViolation);
        }
        let taken = self.address_spaces.remove(&asid).map(|space| space.cr3_value);
        // Its records go with it; they were never removed before, and the
        // kernel heap held one per page every process had ever mapped.
        if let Some(root) = taken {
            let root = root.as_u64() & !0xFFF;
            self.mappings.retain(|&(owner, _), _| owner != root);
        }
        directory::withdraw(asid);
        Ok(taken)
    }
}

/// Zero and free a taken address space frames and tables, then its root.
/// Called without the manager lock (api/address_space.rs): a gigabyte is
/// 262144 pages zeroed one by one, and under the lock the map of every other CPU,
/// fault and switch waited the whole walk, a second and more, long enough for
/// the call of a driver to time out.
///
/// # Safety
///
/// `cr3` is a root take_address_space just returned, and the contract of
/// api::cleanup_address_space_keeping holds for it: no CPU is on it, no one
/// else touches its frames, and `keep` (sorted) holds every frame shared.
pub(in crate::memory::paging::manager) unsafe fn free_taken(cr3: PhysAddr, keep: &[PhysAddr]) {
    /*
     * SAFETY: the root was removed from the manager table and the
     * directory under the lock, so from then no cpu switches to it or maps
     * into it; that none is on it already, and that no one else touches its
     * frames, is the contract of this function.
     */
    unsafe { teardown_user_half(cr3, keep) };
    // Its TLB tag goes first: freed, the frame can be the next root.
    crate::arch::paging::retire_root(cr3.as_u64());
    let _ = frame_alloc::deallocate_frame(cr3);
}
