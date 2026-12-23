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

//! The one stop phase of the machine (stop_phase.rs), and the calls the
//! power-off path and the locks it needs make on it.

use spin::{Mutex, MutexGuard, RwLock, RwLockReadGuard};

use super::stop_phase::StopPhase;

static PHASE: StopPhase = StopPhase::new();

/// See `StopPhase::begin`.
pub(crate) fn stop_begins() {
    PHASE.begin();
}

/// See `StopPhase::alone`.
///
/// # Safety
/// The contract of `StopPhase::alone`.
pub(crate) unsafe fn stop_done() {
    // SAFETY: the caller's contract is the same.
    unsafe { PHASE.alone() };
}

pub(crate) fn stop_begun() -> bool {
    PHASE.begun()
}

/// Whether this is the last CPU running, with interrupts masked for good.
pub(crate) fn last_cpu() -> bool {
    PHASE.is_alone()
}

/// How many locks the way out gave up on so far.
pub(crate) fn missed_locks() -> u32 {
    PHASE.missed()
}

/// See `StopPhase::lock`.
pub(crate) fn lock_to_stop<T>(lock: &Mutex<T>) -> Option<MutexGuard<'_, T>> {
    PHASE.lock(lock)
}

/// See `StopPhase::read`.
pub(crate) fn read_to_stop<T>(lock: &RwLock<T>) -> Option<RwLockReadGuard<'_, T>> {
    PHASE.read(lock)
}

/// See `StopPhase::free`.
pub(crate) fn free_after_stop<T>(lock: &Mutex<T>) {
    PHASE.free(lock);
}
