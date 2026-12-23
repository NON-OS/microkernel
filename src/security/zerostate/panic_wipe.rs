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

//! What a panic wipes before the machine goes off.
//!
//! A panic stops the machine with every byte it held still in DRAM, and
//! `terminate` wipe cannot run here: it takes the process table, the pager
//! and the allocator, and the panic may have been raised holding any of them.
//! So the order is:
//!
//! 1. Stop the other CPUs (the panic handler NMI or IPI) and wait, for a
//!    bounded time, for each to say it has halted.
//! 2. Read what soft-off needs (`arch::power::prepare`), zero the key of the
//!    data volume and drop the RAM log: the last locks this path tries, and
//!    it never waits for one.
//! 3. Wipe: the kernel heap, by the extent the allocator keeps in two
//!    atomics, minus the stack of the panic path and the kernel image
//!    (`panic_plan`). No lock, no allocation and no log from here on.
//! 4. Soft-off from what step 2 read (`arch::power::enter`).
//!
//! The heap is where the map of the key vault, IPC payloads and the file caches
//! live, so they go with it; the key of the data volume is in a static. Process memory is not
//! reached: its frames come from the page allocator, and finding them takes
//! the locks above (docs/security/privacy-guarantees.md says what that
//! leaves). Page tables come from the page allocator too, never the heap, so
//! the wipe does not reach the tables the CPU is walking.

use super::panic_plan::{plan, Span, MAX_SPANS};
use super::panic_stack::stack_keep;
use crate::arch::power::{enter, PowerOff, Wiped};
use crate::memory::layout::KSTACK_SIZE;
use crate::security::hardening::memory_sanitization::zero::secure_zero;
use crate::sys::serial::println;

/// Wipe and power off. Called once, from the panic handler, after everything
/// it prints has been printed and the other CPUs have been stopped
/// (`smp::others_halted` says whether they confirmed it).
pub(crate) fn panic_wipe_and_off() -> ! {
    crate::smp::stop_begins();
    let off = crate::arch::power::prepare();
    // The log ring and the serial tail are statics the heap span below
    // misses. The lines of a panic are already printed; a held lock leaves that
    // buffer as it is (NKA-2026-044).
    // The volume key goes first: it opens what stays on the disk.
    if !crate::fs::blockfs_volume::state::wipe_key_now() {
        println(b"[ZEROSTATE] panic: volume key not wiped: its lock was held");
    }
    if !crate::log::wipe_ram_log() {
        println(b"[ZEROSTATE] panic: kernel log not wiped: its lock was held");
    }
    if !crate::sys::serial::tail::wipe() {
        println(b"[ZEROSTATE] panic: serial tail not wiped: its lock was held");
    }

    for (start, size) in crate::memory::heap::get_allocator().extents().into_iter().flatten() {
        let heap = Span { start: start as u64, end: (start as u64).saturating_add(size as u64) };
        let sp = crate::arch::stack_pointer();
        let stack = stack_keep(sp, KSTACK_SIZE as u64);
        let mut keep = [Span { start: 0, end: 0 }; 5];
        keep[0] = stack;
        for (slot, s) in keep[1..].iter_mut().zip(crate::memory::layout::kernel_sections().iter()) {
            *slot = Span { start: s.start, end: s.end };
        }
        let mut spans = [Span { start: 0, end: 0 }; MAX_SPANS];
        if let Some(n) = plan(heap, &keep, &mut spans) {
            for s in &spans[..n] {
                // SAFETY: each span lies inside the window of the heap, which the
                // allocator mapped read-write for the kernel and set once at
                // init; the other CPUs were stopped, and no span overlaps the
                // stack this runs on or the kernel image (`panic_plan`).
                unsafe { secure_zero(s.start as *mut u8, (s.end - s.start) as usize) };
            }
        }
    }
    println(b"[ZEROSTATE] panic: the wipe has finished; handing over to the firmware");
    enter(PowerOff::Shutdown, off, Wiped::HeapOnly)
}
