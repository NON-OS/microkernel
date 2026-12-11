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

//! Reaching and creating page tables, for every walker in this module.

use super::descend::{last_table, Stop, Tables, ENTRIES};
use crate::memory::addr::PhysAddr;
use crate::memory::paging::constants::{PAGE_SIZE_4K, PAGE_TABLE_ENTRIES};
use crate::memory::paging::error::{PagingError, PagingResult};
use crate::memory::{frame_alloc, layout};

/// The directmap view of the table at `pa`.
pub(super) fn table_at(pa: PhysAddr) -> *mut [u64; PAGE_TABLE_ENTRIES] {
    (layout::DIRECTMAP_BASE + pa.as_u64()) as *mut [u64; PAGE_TABLE_ENTRIES]
}

/// Page tables reached through the directmap, frames from the allocator.
/// Built only by `direct`, whose caller vouches for the roots it walks.
pub(super) struct Direct {
    _vouched: (),
}

/// # Safety
///
/// Every root walked through the result is the root of an address space
/// this manager keeps, the caller holds the manager lock for as long as
/// the result lives, and nothing outside the manager writes those tables
/// meanwhile: so each table a walk reaches is the one at that address, and
/// no other reference to it is live.
pub(super) unsafe fn direct() -> Direct {
    Direct { _vouched: () }
}

// SAFETY: `table` turns a physical address into its directmap view, which
// covers all physical memory; `direct` caller vouches that each address a
// walk passes is a table of a kept address space under the held lock.
// `fresh` zeroes a frame the allocator has just handed out, named by no
// table until the walk writes its entry.
unsafe impl Tables for Direct {
    fn table(&mut self, pa: u64) -> &mut [u64; ENTRIES] {
        // SAFETY: by the contract of the impl above, `pa` is a live table that no
        // other reference borrows while this one is used.
        unsafe { &mut *table_at(PhysAddr::new(pa)) }
    }

    fn fresh(&mut self) -> Option<u64> {
        let new = frame_alloc::allocate_frame()?;
        let at = (layout::DIRECTMAP_BASE + new.as_u64()) as *mut u8;
        // SAFETY: the frame came from the allocator just now, is 4 KiB and
        // used by nobody else, and the directmap maps it writable at `at`.
        unsafe { core::ptr::write_bytes(at, 0, PAGE_SIZE_4K) };
        Some(new.as_u64())
    }
}

/// The last-level table for `va` under `cr3`, its stops as paging errors:
/// a block on the way is `block`, since only the caller knows whether it
/// was writing a leaf (AlreadyMapped) or clearing one (InvalidPageSize).
pub(super) fn last_at(
    t: &mut Direct,
    cr3: PhysAddr,
    va: u64,
    grow: bool,
    block: PagingError,
) -> PagingResult<*mut [u64; ENTRIES]> {
    match last_table(t, cr3.as_u64(), va, grow) {
        Ok(pa) => Ok(table_at(PhysAddr::new(pa))),
        Err(Stop::Absent(4)) => Err(PagingError::Pml4NotPresent),
        Err(Stop::Absent(3)) => Err(PagingError::PdptNotPresent),
        Err(Stop::Absent(_)) => Err(PagingError::PdNotPresent),
        Err(Stop::Block(_)) => Err(block),
        Err(Stop::NoFrame) => Err(PagingError::FrameAllocationFailed),
    }
}
