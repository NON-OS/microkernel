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


//! The power-off wipe: devices quiesced, then every place a secret may be left.

use super::api::sanitize_process_memory;
use super::erase::dod_5220_erase;
use super::kernel_stacks::wipe_kernel_stacks;
use super::state::SANITIZATION_LEVEL;
use super::types::SanitizationLevel;
use core::sync::atomic::Ordering;

/// The power-off wipe. `others_halted` is whether every other CPU said it
/// halted: only then are the paging lock taken over and the kernel stacks
/// zeroed, since a CPU still running may be on any of them.
pub fn zerostate_shutdown_wipe(others_halted: bool) {
    crate::log::info!("[SANITIZE] ZeroState shutdown wipe initiated");

    let saved_level = SANITIZATION_LEVEL.load(Ordering::Relaxed);
    SANITIZATION_LEVEL.store(SanitizationLevel::Paranoid as u64, Ordering::SeqCst);

    // Devices first: one still mastering the bus would write packet and block
    // buffers back behind the wipe. Then the frames those grants hold, which
    // belong to no process VMA and no heap, so nothing below reaches them.
    let _ = crate::hardware::broker::quiesce_all_devices();
    let _ = crate::hardware::broker::dma_wipe_live_grants();

    for process in crate::process::enumerate_all_processes() {
        sanitize_process_memory(process.pid as u64);
    }

    // The VMAs of a process need not name every page it maps: the data of its image,
    // an arena or a stack can lie outside them. Its page tables name them
    // all, so every live address space is walked and scrubbed as well.
    if crate::memory::paging::manager::scrub_every_user_space(others_halted).is_none() {
        crate::sys::serial::print(b"[ZS] user frames not scrubbed: the paging lock is held\n");
    }

    // Kernel stacks hold what the kernel did for each process: bytes copied
    // in from user space, key material a syscall touched. They come from the
    // page allocator, so neither the heap erase nor the process wipe reaches
    // them.
    if others_halted {
        wipe_kernel_stacks();
    } else {
        crate::sys::serial::print(b"[ZS] kernel stacks not wiped: a cpu did not halt\n");
    }

    // The host and domain names the person typed live in statics, which the
    // heap erase below never reaches.
    crate::sys::policy::hostname_wipe();

    // The key vault walks a map that lives in the heap, so it has to run while
    // the heap is still readable.
    crate::crypto::vault::zeroize_all_keys();

    SANITIZATION_LEVEL.store(saved_level, Ordering::SeqCst);
    crate::log::info!("[SANITIZE] ZeroState shutdown wipe complete");

    // The kernel log RAM buffer and the serial tail MkLogTail reads are
    // statics, outside the heap, so the erase below never reaches them. They
    // go after the last line above, so nothing logged during the wipe
    // survives them, and a buffer whose lock was held, so not wiped, is said
    // before the tail goes (NKA-2026-044).
    if !crate::log::wipe_ram_log() {
        crate::sys::serial::print(b"[ZS] kernel log not wiped: its lock was held\n");
    }
    if !crate::sys::serial::tail::wipe() {
        crate::sys::serial::print(b"[ZS] serial tail not wiped: its lock was held\n");
    }

    // The heap goes last and nothing may allocate afterwards, because the
    // erase covers the free list of the allocator. terminate() calls into the
    // firmware from here, which does not allocate.
    //
    // The extent comes from the allocator, not from layout::KHEAP_BASE. That
    // window is only mapped by heap::init, which never runs: init_bootstrap
    // claims the heap first and init returns early once it is initialized. The
    // wipe was erasing an unmapped range while every heap-resident secret, IPC
    // payloads and loader scratch among them, stayed in DRAM.
    for (start, size) in crate::memory::heap::get_allocator().extents().into_iter().flatten() {
        // SAFETY: an extent the heap allocator owns and mapped writable; at
        // shutdown nothing allocates or reads the heap again (see above).
        unsafe { dod_5220_erase(start, size) };
    }
}
