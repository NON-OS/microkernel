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


//! `Move` and `Delete`. Neither may hide a descendant from an ancestor
//! revoke: the children of a moved slot follow it to its new slot, and a deleted
//! the children of the slot hang off its own parent, as the mapping database of seL4 does.

use super::slot::{admits, get, handle_ok, put, reparent};
use super::types::{CapError, Handle, Pid, SlotRef, Table};

fn tick(clock: &mut u64) -> Result<(), CapError> {
    match clock.checked_add(1) {
        Some(n) => {
            *clock = n;
            Ok(())
        }
        None => Err(CapError::ClockExhausted),
    }
}

/// Move the capability at `src` to the empty `dst`, in `caller` table.
pub(super) fn move_cap(
    tables: &mut [Table],
    clock: &mut u64,
    caller: Pid,
    src: Handle,
    dst: Handle,
) -> Result<(), CapError> {
    if !handle_ok(tables, caller, src) || !handle_ok(tables, caller, dst) || src == dst {
        return Err(CapError::BadHandle);
    }
    let from = SlotRef { pid: caller, handle: src };
    let to = SlotRef { pid: caller, handle: dst };
    let k = match get(tables, from) {
        Some(k) => k,
        None => return Err(CapError::Empty),
    };
    if get(tables, to).is_some() {
        return Err(CapError::Occupied);
    }
    if !admits(tables, caller, k.class) {
        return Err(CapError::ClassDenied);
    }
    if clock.checked_add(1).is_none() {
        return Err(CapError::ClockExhausted);
    }
    if !reparent(tables, from, Some(to)) {
        return Err(CapError::IndexBroken);
    }
    put(tables, from, None);
    put(tables, to, Some(k));
    tick(clock)
}

/// Clear the slot at `slot` in `caller` table.
pub(super) fn delete(
    tables: &mut [Table],
    clock: &mut u64,
    caller: Pid,
    slot: Handle,
) -> Result<(), CapError> {
    if !handle_ok(tables, caller, slot) {
        return Err(CapError::BadHandle);
    }
    let at = SlotRef { pid: caller, handle: slot };
    let k = match get(tables, at) {
        Some(k) => k,
        None => return Err(CapError::Empty),
    };
    if clock.checked_add(1).is_none() {
        return Err(CapError::ClockExhausted);
    }
    if !reparent(tables, at, k.parent) {
        return Err(CapError::IndexBroken);
    }
    put(tables, at, None);
    tick(clock)
}
