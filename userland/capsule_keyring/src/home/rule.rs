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

//! What a lock op does about the kept homes, with no I/O: whether a
//! change may give them up, what a change kept back answers, and whether a
//! blob the shell wrote is the one held.

use nonos_lock::wire::{E_BUSY, E_STUCK};

/// A change sent as giving up the kept homes is taken only when their
/// master does not open; a plain change always is.
pub fn may_give_up(give_up: bool, stuck: bool) -> bool {
    !give_up || stuck
}

/// The answer to a change the homes kept back: the person is asked to give
/// them up only when their master does not open.
pub fn not_kept(stuck: bool) -> i32 {
    if stuck {
        E_STUCK
    } else {
        E_BUSY
    }
}

/// Whether `written` is the blob held, so the master it carries is on the disk.
pub fn kept_is_held(held: &[u8], written: &[u8]) -> bool {
    !held.is_empty() && held == written
}
