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

//! The rule of the slots `on_cpu` describes, pure over its atomics, so a
//! model checker runs every interleaving of switches, settles and wakes on
//! several CPUs (wake_slot_proofs).

use super::on_cpu_sync::{fence, AtomicU32, Ordering};

/// What a switch found in the slots of its CPU, and the pid it stopped
/// naming as left (0 for none).
pub(crate) struct Entered {
    pub(crate) owned: u32,
    pub(crate) leaving: u32,
    pub(crate) freed: u32,
}

/// The CPU of `owned` and `leaving` leaves for `next`: `LEAVING` names the
/// pid it runs before `OWNED` names `next`. A pid still named as left is put
/// out by that store, and this CPU, running on the stack of the pid it owns,
/// is off the stack of that one: it comes back as `freed`, for the caller to
/// say it is claimable, and the slots to put back on an undo name it no
/// more. Put out unsaid, it stayed in the run queue with no CPU told of it.
pub(crate) fn enter(owned_slot: &AtomicU32, leaving_slot: &AtomicU32, next: u32) -> Entered {
    let owned = owned_slot.load(Ordering::Relaxed);
    let leaving = leaving_slot.load(Ordering::Relaxed);
    let mut freed = 0;
    if owned != next {
        if owned != 0 {
            leaving_slot.store(owned, Ordering::SeqCst);
            if leaving != 0 && leaving != owned {
                freed = leaving;
            }
        }
        owned_slot.store(next, Ordering::SeqCst);
    }
    Entered { owned, leaving: if freed != 0 { 0 } else { leaving }, freed }
}

/// The CPU of `leaving_slot` is off the stack it was leaving: the pid it
/// stops naming, 0 for none.
pub(crate) fn release(leaving_slot: &AtomicU32) -> u32 {
    let left = leaving_slot.load(Ordering::Relaxed);
    if left != 0 {
        leaving_slot.store(0, Ordering::SeqCst);
    }
    left
}

/// `left` is named by this CPU no more. If it is queued, it is claimable
/// only from now on, so an idle CPU is told. The fence pairs with the one
/// in `tell`: either the waker reads the slot still naming the pid, or this
/// reads the queue already holding it.
pub(crate) fn announce(left: u32, queued: impl FnOnce(u32) -> bool, wake_idle: impl FnOnce()) {
    fence(Ordering::SeqCst);
    if queued(left) {
        wake_idle();
    }
}

/// Whom to tell of `pid`, just queued by CPU `me`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tell {
    /// The CPU that owns it, which alone may claim it.
    Owner(usize),
    /// This CPU owns it: it is yielding or being preempted and reaches the
    /// pick itself.
    Itself,
    /// A CPU is leaving it; that CPU says so once it is off its stack.
    Nobody,
    /// Nobody names it: any idle CPU.
    AnyIdle,
}

/// Whom to tell of `pid`, read from the slots of every CPU, `OWNED` before
/// `LEAVING`, as `on_cpu::named_by` reads them.
pub(crate) fn tell(owned: &[AtomicU32], leaving: &[AtomicU32], me: usize, pid: u32) -> Tell {
    fence(Ordering::SeqCst);
    if let Some(cpu) = owned.iter().position(|s| s.load(Ordering::SeqCst) == pid) {
        return if cpu == me { Tell::Itself } else { Tell::Owner(cpu) };
    }
    if leaving.iter().any(|s| s.load(Ordering::SeqCst) == pid) {
        return Tell::Nobody;
    }
    Tell::AnyIdle
}
