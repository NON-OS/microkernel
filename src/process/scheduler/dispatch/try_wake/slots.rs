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

//! The wakes an interrupt had to leave, kept in slots of pids (0 is free)
//! until a tick can make them. Pure over its atomics, so a model checker
//! runs every interleaving of keepers and drains (wake_slot_proofs).

use super::slot_sync::{AtomicU32, Ordering};

/// Keep `pid`: it is in a slot already, or goes into a free one. False: no
/// slot was free, and the caller keeps the wake some other way.
pub(crate) fn keep(slots: &[AtomicU32], pid: u32) -> bool {
    for slot in slots {
        let held = slot.load(Ordering::Acquire);
        if held == pid {
            return true;
        }
        if held == 0 && slot.compare_exchange(0, pid, Ordering::AcqRel, Ordering::Acquire).is_ok() {
            return true;
        }
    }
    false
}

/// Try each kept wake with `wake` (true: made, or nobody left to make it
/// for). One not made is kept again, in any free slot, never only in the
/// one it came from: another CPU can take that slot between the take and
/// the keep, and the wake put back there alone was dropped while other
/// slots stood free. False when one could not be kept, all slots taken.
pub(crate) fn drain(slots: &[AtomicU32], mut wake: impl FnMut(u32) -> bool) -> bool {
    let mut all = true;
    for slot in slots {
        let pid = slot.swap(0, Ordering::AcqRel);
        if pid != 0 && !wake(pid) {
            all &= keep(slots, pid);
        }
    }
    all
}

/// Whether any wake is still kept.
pub(crate) fn pending(slots: &[AtomicU32]) -> bool {
    slots.iter().any(|slot| slot.load(Ordering::Acquire) != 0)
}
