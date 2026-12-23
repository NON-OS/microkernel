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

//! The power-off wipe: each part of `wipe_order`, wired to the machine.

use super::api::sanitize_process_memory;
use super::erase::erase_seeded;
use super::kernel_stacks::wipe_kernel_stacks;
use super::wipe_order::{wipe, Parts};
use crate::arch::power::Wiped;

/// The power-off wipe, by the last CPU running, interrupts masked.
/// `others_halted` is whether every other CPU said it halted: only then are
/// the kernel stacks zeroed and the locks the walks need taken over.
///
/// Nothing here logs, allocates or frees: the logger and the heap may be held
/// by a CPU that halted, and a wait on either would never end.
pub(crate) fn zerostate_shutdown_wipe(others_halted: bool) -> Wiped {
    match wipe(&mut Machine, others_halted) {
        true => Wiped::Whole,
        false => Wiped::Partly,
    }
}

struct Machine;

impl Parts for Machine {
    fn devices(&mut self) -> bool {
        crate::hardware::broker::quiesce_all_devices().is_some()
    }

    fn volume_key(&mut self) -> bool {
        crate::fs::blockfs_volume::state::wipe_key_now()
    }

    fn key_vault(&mut self) -> bool {
        crate::crypto::vault::zeroize_all_keys()
    }

    fn dma_frames(&mut self) -> bool {
        crate::hardware::broker::dma_wipe_live_grants().is_some()
    }

    fn boot_frame(&mut self) -> bool {
        crate::kernel_core::init::framebuffer::wipe_boot_frame()
    }

    fn user_spaces(&mut self, halted: bool) -> bool {
        crate::memory::paging::manager::scrub_every_user_space(halted).is_some()
    }

    fn process_ranges(&mut self) -> bool {
        let mut each = true;
        let table = crate::process::get_process_table();
        table.each_to_stop(|pcb| each &= sanitize_process_memory(pcb)) && each
    }

    fn kernel_stacks(&mut self) -> bool {
        wipe_kernel_stacks()
    }

    fn names(&mut self) -> bool {
        crate::sys::policy::hostname_wipe()
    }

    fn log(&mut self) -> bool {
        crate::log::wipe_ram_log()
    }

    fn serial_tail(&mut self) -> bool {
        crate::sys::serial::tail::wipe()
    }

    // The extent comes from the allocator, not from layout::KHEAP_BASE, a
    // window only heap::init maps, which returns early once init_bootstrap
    // has claimed the heap.
    fn heap(&mut self) -> bool {
        // The seed keeps no secret, the last pass being zeros, so the clock
        // gives it: the generator's lock may be held by a halted CPU.
        let seed = crate::time::now_ns();
        let mut set = 0;
        for (start, size) in crate::memory::heap::get_allocator().extents().into_iter().flatten() {
            // SAFETY: an extent the heap allocator owns and mapped writable;
            // nothing allocates or reads the heap after this.
            set += unsafe { erase_seeded(start, size, seed) };
        }
        set == 0
    }

    fn say(&mut self, line: &'static [u8]) {
        crate::sys::serial::println(line);
    }
}
