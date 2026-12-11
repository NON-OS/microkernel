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

extern crate alloc;
use alloc::vec::Vec;

use crate::boot::handoff::BootHandoffV1;
use crate::memory::addr::PhysAddr;
use crate::sys::serial;

use super::boot_frames::reserve_boot_frames;
use super::fallback::{clipped, largest, whole_span};
use super::low_dma::find_low_dma_region;
use super::span::{reserve_gaps, say_managed};

pub(crate) fn init_memory(handoff: &BootHandoffV1) {
    /*
     * The allocator manages the span from the lowest usable frame to the
     * highest, every frame between regions marked in use before anything
     * allocates. When the bitmap of that span cannot be had it manages the
     * largest usable region alone. Both come from the map of the firmware and
     * nothing else: with no usable memory in it the kernel does not boot.
     */
    // SAFETY: the handoff is that of the loader, checked by the entry; its map is
    // the entry array the loader left, read through the direct map.
    let raw: Vec<(u64, u64)> = unsafe { handoff.mmap.usable_regions().collect() };
    let usable = clipped(&raw, crate::memory::phys::MAX_PHYSICAL_MEMORY);
    let Some(span) = whole_span(&usable) else {
        refuse(b"[MEM] FATAL: the loader's memory map has no usable memory; not booting")
    };
    let managed = if manage(span) {
        span
    } else {
        serial::println(b"[MEM] the whole span refused; managing the largest region");
        match largest(&usable) {
            Some(r) if manage(r) => r,
            _ => refuse(b"[MEM] FATAL: the frame allocator could not start; not booting"),
        }
    };
    reserve_gaps(handoff);
    if !reserve_boot_frames(handoff) {
        refuse(b"[MEM] FATAL: the live page tables could not be read; not booting");
    }
    say_managed(managed.0, managed.1);
    /*
     * The low DMA pool is carved from usable memory below 4 GiB and its
     * frames are reserved, so the allocator never hands one out twice.
     */
    let (dma_base, dma_pages) = find_low_dma_region(handoff);
    crate::memory::phys::reserve(dma_base, dma_base + dma_pages as u64 * 0x1000);
    crate::hardware::broker::dma::init_display_pool();
    crate::hardware::broker::dma::init_low32_pool(dma_base, dma_pages);
}

fn manage((start, end): (u64, u64)) -> bool {
    crate::memory::phys::init(PhysAddr::new(start), PhysAddr::new(end)).is_ok()
}

fn refuse(why: &[u8]) -> ! {
    serial::println(why);
    crate::arch::halt_loop()
}
