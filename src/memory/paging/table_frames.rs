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

//! Where every x86_64 page-table frame comes from and goes back to. Built
//! with nonos-ro-page-tables, the kernel table pool alone (table_pool.rs):
//! when it cannot grow no table is given and the mapping that wanted one is
//! refused, never served from an ordinary frame. Otherwise the frame
//! allocator, as before. A table is zeroed through the store before it is
//! linked, and under the switch before it goes back to the pool.

use crate::memory::addr::PhysAddr;
use crate::memory::layout::DIRECTMAP_BASE;

/// A zeroed table frame, or None.
pub fn take() -> Option<PhysAddr> {
    #[cfg(feature = "nonos-ro-page-tables")]
    let pa = super::table_pool::take()?;
    #[cfg(not(feature = "nonos-ro-page-tables"))]
    let pa = crate::memory::frame_alloc::allocate_frame()?;
    // SAFETY: a frame just taken, which no table names yet, whole under the
    // directmap.
    super::entry_store::clear(unsafe { table(pa) });
    Some(pa)
}

/// A table frame no table and no CPU names any more, given back.
pub fn give(pa: PhysAddr) {
    #[cfg(feature = "nonos-ro-page-tables")]
    {
        // SAFETY: the caller's contract: nothing names the frame any more.
        super::entry_store::clear(unsafe { table(pa) });
        if super::table_pool::give(pa) {
            return;
        }
    }
    let _ = crate::memory::frame_alloc::deallocate_frame(pa);
}

/// # Safety
/// `pa` is a table frame nothing else borrows meanwhile.
unsafe fn table(pa: PhysAddr) -> &'static mut [u64; 512] {
    // SAFETY: the caller's contract; the directmap holds every frame.
    unsafe { &mut *((DIRECTMAP_BASE + pa.as_u64()) as *mut [u64; 512]) }
}
