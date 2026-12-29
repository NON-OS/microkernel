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

//! Wakes an interrupt had to leave, kept until a tick can make them.

use super::retry::try_wake_now;
use super::slot_sync::AtomicU32;
use super::slots;

/*
 * Wakes an interrupt could not do on the spot (slots.rs). A full list falls
 * back to the retry of the caller (false), as before. A wake whose retry
 * fails and finds no slot left is not lost for good: every waker that keeps
 * one here leaves the sleeper's own deadline in the sleep table, so the tick
 * sweep makes it at that deadline (sweep.rs).
 */
const DEFERRED_SLOTS: usize = 64;
static DEFERRED: [AtomicU32; DEFERRED_SLOTS] = [const { AtomicU32::new(0) }; DEFERRED_SLOTS];

pub(super) fn defer(pid: u32) -> bool {
    slots::keep(&DEFERRED, pid)
}

/// Whether a wake is still put off, for the timer to come back for it.
pub fn deferred_pending() -> bool {
    slots::pending(&DEFERRED)
}

/// Run the wakes interrupts had to leave, from the timer tick of every CPU. A
/// state still held elsewhere stays for the next tick.
pub fn drain_deferred() {
    let _ = slots::drain(&DEFERRED, try_wake_now);
}
