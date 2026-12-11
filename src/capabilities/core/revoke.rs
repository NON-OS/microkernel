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


//! `Revoke`: every capability derived from a slot, in every table, is
//! cleared, and the slot itself stays (Formal.Cap RevokePost). The
//! derived ones are the subtree of the slot in the derivation index (links.rs),
//! walked in post-order: at a slot with children, go down to its first;
//! at one without, clear it and go up to its parent. Each turn goes down
//! or clears one, so the work is the subtree, not every slot of every table.

use super::links::at;
use super::slot::{get, handle_ok, put};
use super::types::{CapError, Handle, Pid, SlotRef, Table};

/// Revoke everything derived from `slot` in `caller` table. BadHandle,
/// Empty and ClockExhausted are found before anything is written.
pub(super) fn revoke(
    tables: &mut [Table],
    clock: &mut u64,
    caller: Pid,
    slot: Handle,
) -> Result<(), CapError> {
    if !handle_ok(tables, caller, slot) {
        return Err(CapError::BadHandle);
    }
    let a = SlotRef { pid: caller, handle: slot };
    if get(tables, a).is_none() {
        return Err(CapError::Empty);
    }
    let next = match clock.checked_add(1) {
        Some(n) => n,
        None => return Err(CapError::ClockExhausted),
    };
    /*
     * Each turn goes down one level or clears one slot, and the index is
     * the parent relation inverse, whose chains the clock bounds, so the
     * walk ends within twice the slots there are. Running out would mean
     * the index is not that inverse: no partial revoke is returned.
     */
    let mut slots: usize = 0;
    let mut t = 0;
    while t < tables.len() {
        slots = slots.saturating_add(tables[t].slots.len());
        t += 1;
    }
    let mut fuel = slots.saturating_mul(2).saturating_add(2);
    let mut cur = a;
    loop {
        if fuel == 0 {
            unreachable!("the derivation index is not the parent inverse");
        }
        fuel -= 1;
        let down = at(tables, cur).first;
        if let Some(child) = down {
            cur = child;
            continue;
        }
        if cur == a {
            break;
        }
        let up = match get(tables, cur) {
            Some(k) => k.parent,
            None => None,
        };
        put(tables, cur, None);
        match up {
            Some(p) => cur = p,
            None => unreachable!("a listed child has no parent"),
        }
    }
    *clock = next;
    Ok(())
}
