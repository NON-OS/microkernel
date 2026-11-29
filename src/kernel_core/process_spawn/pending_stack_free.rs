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

//! Deferred per-process kernel stack release. Teardown runs on the
//! dying capsule's own kernel stack, so the actual `free_guarded`
//! has to wait until the CPU has context-switched off it. The list
//! is per-CPU; only the originating core drains its own deferred
//! stacks, which keeps the API correct once SMP goes live.
//! `pending_stack_held` decides which entries may go.

extern crate alloc;

use alloc::vec::Vec;
use core::sync::atomic::Ordering;
use spin::Mutex;

use crate::arch::{Arch, ArchOps};
#[cfg(not(target_arch = "aarch64"))]
use crate::memory::addr::VirtAddr;
#[cfg(not(target_arch = "aarch64"))]
use crate::memory::buddy_alloc::free_guarded;
use crate::process::core::{Pid, PROCESS_TABLE};
#[cfg(not(target_arch = "aarch64"))]
use crate::process::userspace::constants::KERNEL_STACK_SIZE;
use crate::smp::MAX_CPUS;

static PENDING: [Mutex<Vec<(Pid, u64)>>; MAX_CPUS] = [const { Mutex::new(Vec::new()) }; MAX_CPUS];

#[inline]
fn slot() -> &'static Mutex<Vec<(Pid, u64)>> {
    let idx = crate::arch::cpu::dense_cpu_index().unwrap_or(Arch::current_cpu_id() as usize);
    &PENDING[if idx < MAX_CPUS { idx } else { 0 }]
}

pub(crate) fn defer_release(pid: Pid) {
    let pcb = match PROCESS_TABLE.find_by_pid(pid) {
        Some(p) => p,
        None => return,
    };
    let top = pcb.kernel_stack_top.swap(0, Ordering::AcqRel);
    if top == 0 {
        return;
    }
    slot().lock().push((pid, top));
}

pub(crate) fn drain() {
    // Called from the timer trap. `try_lock` so the trap handler never
    // spins on a `defer_release` caller: they share a CPU and the
    // syscall path holds the lock with interrupts on. A missed tick is
    // harmless; the next tick drains the same entries.
    let drained: Vec<u64> = match slot().try_lock() {
        Some(mut q) => {
            if q.is_empty() {
                return;
            }
            super::pending_stack_held::take_unheld(&mut q)
        }
        None => return,
    };
    for top in drained {
        release(top);
    }
}

/// Give back the stack whose top is `top`: a slot of the stack window on
/// aarch64 (`arch::aarch64::mmu::free_thread_stack`), guarded pages anywhere
/// else.
#[cfg(target_arch = "aarch64")]
fn release(top: u64) {
    if let Err(e) = crate::arch::aarch64::mmu::free_thread_stack(top) {
        let mut l = crate::sys::serial::Line::new();
        l.str(b"[KSTACK] free refused at ").hex(top).str(b": ").str(e.as_str().as_bytes()).end();
    }
}

#[cfg(not(target_arch = "aarch64"))]
fn release(top: u64) {
    let base = VirtAddr::new(top - KERNEL_STACK_SIZE as u64);
    if free_guarded(base, super::kernel_stack::KERNEL_STACK_PAGES).is_err() {
        let mut l = crate::sys::serial::Line::new();
        l.str(b"[KSTACK] free refused at ").hex(base.as_u64()).str(b": its pages stay mapped").end();
    }
}
