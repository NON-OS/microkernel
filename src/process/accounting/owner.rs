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

//! Who holds each slot of a per-process counter table. Processes and
//! threads take ids from one allocator, so two live ids can map to one
//! slot. A slot answers to the one id that claimed it: no id is charged,
//! shown or cleared the counts of another, which the process list hides
//! from other callers as a timing channel (procstat_redact.rs).

use core::sync::atomic::{fence, AtomicU32, Ordering};

/// The owner of each of `N` slots, 0 when free. Id 0 is the kernel before
/// any process exists and never owns one.
pub struct Owners<const N: usize>([AtomicU32; N]);

impl<const N: usize> Owners<N> {
    pub const fn empty() -> Self {
        Self([const { AtomicU32::new(0) }; N])
    }

    /// The slot of `pid`.
    pub const fn slot(pid: u32) -> usize {
        pid as usize % N
    }

    /// Whether `pid` holds its slot; only then is it charged or read.
    #[inline]
    pub fn holds(&self, pid: u32) -> bool {
        pid != 0 && self.0[Self::slot(pid)].load(Ordering::Acquire) == pid
    }

    /// `holds` asked after a read of the counts, ordered after that read: a
    /// count written once another id claimed the slot then answers false.
    #[inline]
    pub fn still_holds(&self, pid: u32) -> bool {
        fence(Ordering::Acquire);
        self.holds(pid)
    }

    /// Give `pid` its slot, zeroed by `zero`, when the slot is free, its own
    /// or held by an id `taken` says has ended. False when another live id
    /// holds it, and `pid` then goes uncounted. Claims are serialized by
    /// their caller (the id allocator lock), so two never race.
    pub fn claim(&self, pid: u32, taken: impl Fn(u32) -> bool, zero: impl FnOnce()) -> bool {
        if pid == 0 {
            return false;
        }
        let owner = &self.0[Self::slot(pid)];
        let held = owner.load(Ordering::Acquire);
        if held != 0 && held != pid && taken(held) {
            return false;
        }
        // Freed and fenced before the counts are zeroed, so a reader that
        // sees a zeroed count sees the slot freed when it asks again. A
        // charge of the old holder no longer races this: it is released
        // only once no CPU runs it (exit/finalize.rs).
        owner.store(0, Ordering::Relaxed);
        fence(Ordering::Release);
        zero();
        owner.store(pid, Ordering::Release);
        true
    }

    /// Free the slot of `pid`, zeroed by `zero`, when `pid` holds it; the
    /// counts of any other owner are left as they are.
    pub fn release(&self, pid: u32, zero: impl FnOnce()) {
        let owner = &self.0[Self::slot(pid)];
        if pid == 0 || owner.load(Ordering::Acquire) != pid {
            return;
        }
        // Zeroed while still held, so no claim can take the slot between.
        zero();
        let _ = owner.compare_exchange(pid, 0, Ordering::AcqRel, Ordering::Acquire);
    }
}
