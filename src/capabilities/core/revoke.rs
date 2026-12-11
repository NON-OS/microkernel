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
//! cleared, and the slot itself stays. Clearing a descendant in place would
//! cut the chain of one below it, so each descendant is first hung directly
//! off the revoked slot, which shortens chains and changes no answer to
//! "derived from it?", and then every child of the slot is cleared.

use super::slot::{get, handle_ok, put};
use super::types::{CapError, Handle, Pid, SlotRef, Table};

/// Whether the capability at `x` is derived from `a`, following at most
/// `fuel` parent links. A parent is older than its child, so the clock bounds
/// every chain.
fn is_desc(tables: &[Table], fuel: u64, x: SlotRef, a: SlotRef) -> bool {
    let mut at = x;
    let mut left = fuel;
    while left > 0 {
        let k = match get(tables, at) {
            Some(k) => k,
            None => return false,
        };
        match k.parent {
            None => return false,
            Some(y) => {
                if y == a {
                    return true;
                }
                at = y;
            }
        }
        left -= 1;
    }
    false
}

/// Revoke everything derived from `slot` in `caller` table.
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
    let fuel = *clock;
    let mut p = 0;
    while p < tables.len() {
        let mut h = 1;
        while h < tables[p].slots.len() {
            let x = SlotRef { pid: p as Pid, handle: h as Handle };
            if is_desc(tables, fuel, x, a) {
                if let Some(mut k) = get(tables, x) {
                    k.parent = Some(a);
                    put(tables, x, Some(k));
                }
            }
            h += 1;
        }
        p += 1;
    }
    p = 0;
    while p < tables.len() {
        let mut h = 1;
        while h < tables[p].slots.len() {
            let x = SlotRef { pid: p as Pid, handle: h as Handle };
            if let Some(k) = get(tables, x) {
                if k.parent == Some(a) {
                    put(tables, x, None);
                }
            }
            h += 1;
        }
        p += 1;
    }
    *clock = next;
    Ok(())
}
