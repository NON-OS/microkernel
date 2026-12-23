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

//! The state of one terminal-run slot and the give back of a spawn that
//! admitted no process, pure, so `kernel_proofs` holds it. A spawn can fail
//! after its slot was held, when the install refuses the argv; the teardown
//! of that process frees the slot, and another caller may reserve it before
//! the failed spawn gives it back. So the give back clears a slot only while
//! it is still reserved by the same caller.

use alloc::string::String;
use alloc::vec::Vec;

pub(crate) enum Slot {
    Free,
    /// A spawn is under way for `parent`; `argv` goes to the process when
    /// it is admitted, before it first runs.
    Reserved {
        parent: u32,
        argv: Vec<String>,
    },
    Held {
        parent: u32,
        pid: u32,
    },
}

/// The give back of `slot` by the spawn of `parent` that admitted nothing:
/// free only while `parent` still holds its reservation.
pub(crate) fn cancel(slot: &mut Slot, parent: u32) {
    if matches!(slot, Slot::Reserved { parent: p, .. } if *p == parent) {
        *slot = Slot::Free;
    }
}
