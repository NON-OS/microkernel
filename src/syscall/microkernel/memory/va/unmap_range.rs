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
//! `unmap_range` unmaps the pages of a pid and frees their frames, handing frames
//! of surfaces another process still maps to the surface registry; returns
//! the count actually unmapped.

use crate::kernel_core::surface_registry::pin::busy;
use crate::kernel_core::surface_registry::pin::held::Held;
use crate::memory::paging::unmap_page;
use crate::memory::VirtAddr;

use super::super::consts::PAGE_SIZE;
use super::map_loop::WINDOW_PAGES;

/*
 * Unmap `pages` pages from `addr` for `pid` and free their frames. Frames of
 * a surface another process still maps are not ours to free: freeing them
 * let the allocator reuse a frame that process kept writing pixels into.
 * They go to the surface registry instead. The range is busy from before
 * the surfaces are read until they are settled (`pin::busy`), so a sibling
 * thread register of these pages meanwhile is refused.
 *
 * Returns how many of the pages were mapped and are now unmapped, which is
 * what munmap accounts and reports (NKA-2026-163).
 */
pub(in super::super) fn unmap_range(pid: u32, addr: u64, pages: u64) -> u64 {
    let len = pages * PAGE_SIZE as u64;
    let _busy = busy::begin(addr, len);
    // The registry holds surfaces by process, not thread.
    let mut held = Held::collect(crate::hardware::broker::holder_of(pid), addr, len);
    let mut gone: u64 = 0;
    for i in 0..pages as usize {
        if i % WINDOW_PAGES == 0 && i > 0 {
            super::window::take_pending_interrupts();
        }
        /*
         * Up to a gigabyte unmapped with interrupts masked. Answer TLB
         * shootdowns between pages; the frame of each page is freed before the
         * next serve point, so no translation is carried across one.
         */
        crate::smp::serve_shootdowns();
        let va = VirtAddr::new(addr + (i * PAGE_SIZE) as u64);
        if let Ok(phys) = unmap_page(va) {
            gone += 1;
            if held.holds(va.as_u64(), phys) {
                continue;
            }
            if crate::memory::frame_alloc::deallocate_frame(phys).is_err() {
                crate::sys::serial::println(b"[MUNMAP] frame_release_failed");
            }
        }
    }
    held.settle();
    gone
}
