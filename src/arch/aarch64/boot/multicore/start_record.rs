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

//! What each secondary is given to start with and what it says while it
//! starts: its stack and index, the last step it reached, and the syndrome of
//! an exception taken before it has the vectors of the kernel
//! (asm/start_step.h, asm/start_vectors.S). The boot CPU writes a record to
//! memory before the CPU starts and reads it again when the CPU did not
//! check in, so one start says where it stopped.
//!
//! A starting CPU writes past every cache until its MMU is on, and a cache
//! line written back by another CPU would undo that, so no two records share
//! one: 128 bytes, the longest line of the CPUs this kernel runs on.

use core::sync::atomic::{AtomicU64, Ordering};

use super::start_step::{Fault, Step};
use crate::arch::aarch64::boot::stack::MAX_CPUS;
use crate::arch::aarch64::mmu::pointer::ram;
use crate::arch::cache_flush::flush_and_fence;

/// The offsets `start_step.h` holds too.
#[repr(C, align(128))]
pub(super) struct Record {
    affinity: AtomicU64,
    /// Zero in a record no CPU was given.
    stack: AtomicU64,
    index: AtomicU64,
    step: AtomicU64,
    /// The exception level a start stopped at by an exception, else zero.
    level: AtomicU64,
    esr: AtomicU64,
    elr: AtomicU64,
    far: AtomicU64,
    /// The physical address of its release word, zero without a spin table.
    release: AtomicU64,
}

impl Record {
    const fn empty() -> Self {
        Self {
            affinity: AtomicU64::new(0),
            stack: AtomicU64::new(0),
            index: AtomicU64::new(0),
            step: AtomicU64::new(0),
            level: AtomicU64::new(0),
            esr: AtomicU64::new(0),
            elr: AtomicU64::new(0),
            far: AtomicU64::new(0),
            release: AtomicU64::new(0),
        }
    }

    fn flush(&self) {
        flush_and_fence(self as *const Self as u64, size_of::<Self>() as u64);
    }
}

#[no_mangle]
pub(super) static AARCH64_START: [Record; MAX_CPUS] = [const { Record::empty() }; MAX_CPUS];

/// Give the CPU at `index` its stack, and note the word a parked one is
/// `release`d by; the address of its record, None when there is none for it.
/// Call before the CPU starts: no other CPU may write the record after that.
pub(super) fn prepare(index: usize, affinity: u64, stack: u64, release: u64) -> Option<u64> {
    let record = AARCH64_START.get(index)?;
    record.affinity.store(affinity, Ordering::Relaxed);
    record.index.store(index as u64, Ordering::Relaxed);
    record.release.store(release, Ordering::Relaxed);
    record.stack.store(stack, Ordering::Release);
    record.flush();
    Some(record as *const Record as u64)
}

/// Whether the parked CPU at `index` is seen to have taken its release: the
/// first stage for Apple silicon clears the word as it leaves its wait.
pub(super) fn took_release(index: usize) -> bool {
    let word = AARCH64_START.get(index).map_or(0, |record| record.release.load(Ordering::Relaxed));
    let Some(at) = (word != 0).then(|| ram::<u64>(word)).flatten() else { return false };
    flush_and_fence(at as u64, 8);
    // SAFETY: `spin_table::release` found this word aligned in RAM the kernel
    // maps and wrote it; only the parked CPU writes it after that.
    unsafe { core::ptr::read_volatile(at) == 0 }
}

/// On the CPU started at `index`, its MMU on: it has come as far as `step`.
pub(super) fn reached(index: usize, step: Step) {
    if let Some(record) = AARCH64_START.get(index) {
        record.step.store(step as u64, Ordering::Release);
        record.flush();
    }
}

/// On the boot CPU: the last step of the CPU at `index`, and the exception
/// that stopped it, read from memory and not from a line cached before.
pub(super) fn last(index: usize) -> (Option<Step>, Option<Fault>) {
    let Some(record) = AARCH64_START.get(index) else { return (None, None) };
    record.flush();
    let level = record.level.load(Ordering::Acquire);
    let fault = (level != 0).then(|| Fault {
        level,
        esr: record.esr.load(Ordering::Relaxed),
        elr: record.elr.load(Ordering::Relaxed),
        far: record.far.load(Ordering::Relaxed),
    });
    (Step::of(record.step.load(Ordering::Acquire)), fault)
}
