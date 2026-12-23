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
use super::bring_up::{bring_up, Refusal, Steps};
use super::low_dma::find_low_dma_region;
use super::span::{keep_ram, say_left_out, say_managed};

pub(crate) fn init_memory(handoff: &BootHandoffV1) {
    /*
     * The allocator manages the span from the lowest usable frame to the
     * highest, every frame between regions marked in use in the same hold
     * of its lock as its init. When the bitmap of that span cannot be had it
     * manages the largest usable region alone. Both come from the
     * firmware map and nothing else (bring_up.rs): with no usable memory
     * in it the kernel does not boot.
     */
    // SAFETY: the handoff is that of the loader, checked by the entry; its map is
    // the entry array the loader left, read through the direct map.
    let mut raw: Vec<(u64, u64)> = unsafe { handoff.mmap.usable_regions().collect() };
    raw.sort_unstable();
    let manage = &mut |(start, end): (u64, u64)| {
        crate::memory::phys::init_keeping(PhysAddr::new(start), PhysAddr::new(end), Some(&raw))
            .is_ok()
    };
    let steps = Steps {
        manage,
        reserve_boot: &mut || reserve_boot_frames(handoff),
        say: &mut |line| serial::println(line),
    };
    let (reach, most) =
        (crate::memory::phys::MAX_PHYSICAL_MEMORY, crate::memory::phys::MAX_MANAGED_SPAN);
    let managed = match bring_up(&raw, reach, most, steps) {
        Ok(span) => span,
        Err(Refusal::NoUsableMemory) => {
            refuse(b"[MEM] FATAL: the loader's memory map has no usable memory; not booting")
        }
        Err(Refusal::AllocatorRefused) => {
            refuse(b"[MEM] FATAL: the frame allocator could not start; not booting")
        }
        Err(Refusal::TablesUnreadable) => {
            refuse(b"[MEM] FATAL: the live page tables could not be read; not booting")
        }
    };
    keep_ram(handoff);
    say_managed(managed.0, managed.1);
    say_left_out(super::fallback::left_out(&raw, managed));
    /*
     * The low DMA pool is carved from usable memory below 4 GiB and its
     * frames are reserved, so the allocator never hands one out twice.
     */
    let (dma_base, dma_pages) = find_low_dma_region(handoff);
    crate::memory::phys::reserve(dma_base, dma_base + dma_pages as u64 * 0x1000);
    crate::hardware::broker::dma::init_display_pool();
    crate::hardware::broker::dma::init_low32_pool(dma_base, dma_pages);
}

fn refuse(why: &[u8]) -> ! {
    serial::println(why);
    crate::arch::halt_loop()
}
