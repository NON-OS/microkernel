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
//! `Kernel`, the kernel `MapOps` for `map_loop`: serves shootdowns, opens
//! interrupt windows, allocates and zeroes frames (refusing one outside the
//! directmap) and maps them, noting a page taken by another thread.

use crate::memory::addr::PhysAddr;
use crate::memory::paging::{map_page_fresh, PagePermissions, PagingError};
use crate::memory::VirtAddr;

use super::super::consts::PAGE_SIZE;
use super::map_loop::MapOps;
use super::rollback_mapped_pages;

/// The steps of the kernel for `map_loop`.
pub(super) struct Kernel {
    pub(super) base: u64,
    pub(super) perms: PagePermissions,
    /// A page of the range was found mapped by another thread meanwhile.
    pub(super) taken: bool,
}

impl MapOps for Kernel {
    type Frame = PhysAddr;

    fn serve_shootdowns(&mut self) {
        crate::smp::serve_shootdowns();
    }

    fn window(&mut self) {
        super::window::take_pending_interrupts();
    }

    fn allocate(&mut self) -> Option<PhysAddr> {
        crate::memory::frame_alloc::allocate_frame()
    }

    fn zero(&mut self, frame: PhysAddr) -> bool {
        // SAFETY: map_loop zeroes only a frame `allocate` just returned, before
        // it is mapped, so the frame is this loop alone.
        let zeroed = unsafe { crate::memory::frame_alloc::zero_frame(frame) };
        // Every frame the allocator manages lies in the directmap. One that
        // did not cannot be cleared: the call is refused and the frame kept
        // out of circulation, never mapped or handed on uncleared.
        if !zeroed {
            crate::sys::serial::println(b"[MMAP] frame_outside_directmap");
        }
        zeroed
    }

    fn map(&mut self, i: usize, frame: PhysAddr) -> bool {
        let va = VirtAddr::new(self.base + (i * PAGE_SIZE) as u64);
        match map_page_fresh(va, frame, self.perms) {
            Ok(()) => true,
            Err(PagingError::AlreadyMapped) => {
                self.taken = true;
                false
            }
            Err(_) => false,
        }
    }

    fn free(&mut self, frame: PhysAddr) {
        if crate::memory::frame_alloc::deallocate_frame(frame).is_err() {
            crate::sys::serial::println(b"[MMAP] frame_release_failed");
        }
    }

    fn rollback(&mut self, mapped: usize) {
        rollback_mapped_pages(self.base, mapped);
    }
}
