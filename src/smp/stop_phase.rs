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

//! Locks once the machine is being stopped. A CPU halted by IPI or NMI may
//! have been holding any lock, or stood in line for one, and never lets go:
//! a plain `lock()` after the stop can spin for ever, with the wipe half done
//! and the power still on. So the CPU that ends the boot marks the phase it
//! is in, and the locks its way out needs are taken through here: waited for
//! as usual while the machine runs, tried for a bounded time while another
//! CPU may still run, and taken from whoever held them once every other CPU
//! has halted. A lock given up on is counted, so the caller can say so.

use core::sync::atomic::{AtomicU32, AtomicU8, Ordering};
use spin::{Mutex, MutexGuard, RwLock, RwLockReadGuard};

const RUNNING: u8 = 0;
const STOPPING: u8 = 1;
const ALONE: u8 = 2;

/// About a millisecond of `pause`: far longer than a running CPU keeps any
/// of these locks.
pub(crate) const TRIES: u32 = 1 << 15;

pub(crate) struct StopPhase {
    phase: AtomicU8,
    missed: AtomicU32,
}

impl StopPhase {
    pub(crate) const fn new() -> Self {
        Self { phase: AtomicU8::new(RUNNING), missed: AtomicU32::new(0) }
    }

    /// The stop is about to be sent: from here no lock is waited for.
    pub(crate) fn begin(&self) {
        self.phase.fetch_max(STOPPING, Ordering::AcqRel);
    }

    /// Every other CPU has halted: from here a held lock is taken over.
    ///
    /// # Safety
    /// No other CPU ever runs again, and this one keeps interrupts masked and
    /// never returns to code that holds a lock, until the power goes. Data a
    /// halted holder was changing may be half changed, which every later
    /// taker must accept.
    pub(crate) unsafe fn alone(&self) {
        self.phase.store(ALONE, Ordering::Release);
    }

    pub(crate) fn begun(&self) -> bool {
        self.phase.load(Ordering::Acquire) != RUNNING
    }

    pub(crate) fn is_alone(&self) -> bool {
        self.phase.load(Ordering::Acquire) == ALONE
    }

    /// How many locks were given up on.
    pub(crate) fn missed(&self) -> u32 {
        self.missed.load(Ordering::Acquire)
    }

    /// `lock`, or `None` when the stop has begun and it stays held.
    pub(crate) fn lock<'a, T>(&self, lock: &'a Mutex<T>) -> Option<MutexGuard<'a, T>> {
        if !self.begun() {
            return Some(lock.lock());
        }
        self.free(lock);
        self.brief(|| lock.try_lock())
    }

    /// `lock` for reading, or `None` when the stop has begun and a writer
    /// keeps it.
    pub(crate) fn read<'a, T>(&self, lock: &'a RwLock<T>) -> Option<RwLockReadGuard<'a, T>> {
        if !self.begun() {
            return Some(lock.read());
        }
        if self.is_alone() && lock.writer_count() != 0 {
            // SAFETY: the writer is on a halted CPU or a task that never runs
            // again (`alone`), so its guard is never used or dropped.
            unsafe { lock.force_write_unlock() };
        }
        self.brief(|| lock.try_read())
    }

    /// Free a lock whose holder never runs again, for a caller that only
    /// tries it. Nothing before every other CPU has halted.
    pub(crate) fn free<T>(&self, lock: &Mutex<T>) {
        if self.is_alone() && lock.is_locked() {
            // SAFETY: as for the writer in `read`.
            unsafe { lock.force_unlock() };
        }
    }

    fn brief<G>(&self, mut attempt: impl FnMut() -> Option<G>) -> Option<G> {
        for _ in 0..TRIES {
            if let Some(guard) = attempt() {
                return Some(guard);
            }
            core::hint::spin_loop();
        }
        self.missed.fetch_add(1, Ordering::AcqRel);
        None
    }
}
