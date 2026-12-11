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

//! The entry of the power-off wipe to the paging manager. The other CPUs are
//! stopped by then and one may hold the lock. When every one of them has
//! said it halted, the lock is taken over: a capsule looping MkMunmap on
//! every CPU held it at the moment of the stop, and the one try the wipe
//! made skipped the frames of every process (NKA-2026-077). When one has not, it
//! is tried once, never waited on: `None` when it is held.

use super::globals::PAGING_MANAGER;

pub fn scrub_every_user_space(others_halted: bool) -> Option<usize> {
    if others_halted {
        // SAFETY: every other CPU has halted and never runs again, so no
        // holder or waiter of the lock touches the manager after this.
        let manager = unsafe { PAGING_MANAGER.take_over() };
        return Some(manager.scrub_user_spaces());
    }
    PAGING_MANAGER.try_lock().map(|manager| manager.scrub_user_spaces())
}
