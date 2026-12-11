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
//! A walk that finds the index is not the inverse of the parent relation stops
//! and says so; the index is then rebuilt from the parent fields and the
//! walk run once more, and a second failure is refused, never a panic.

use super::links::{at, rebuild};
use super::slot::{get, handle_ok, put};
use super::types::{CapError, Handle, Pid, SlotRef, Table};

/// Revoke everything derived from `slot` in `caller` table. BadHandle,
/// Empty and ClockExhausted are found before anything is written. On
/// IndexBroken some of the derivations of the slot may already be cleared, and
/// nothing outside them: a refused revoke only ever removes rights.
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
    if !walk(tables, a) {
        rebuild(tables);
        if !walk(tables, a) {
            return Err(CapError::IndexBroken);
        }
    }
    *clock = next;
    Ok(())
}

/// Every slot of every table.
pub(super) fn slot_count(tables: &[Table]) -> usize {
    let mut n: usize = 0;
    let mut t = 0;
    while t < tables.len() {
        n = n.saturating_add(tables[t].slots.len());
        t += 1;
    }
    n
}

/// Clear `a` subtree in post-order. Each turn goes down one level or
/// clears one slot, and the index is the inverse of the parent relation, whose
/// chains the slot count bounds, so the walk ends within twice the slots
/// there are. False, with what was cleared so far cleared, when it does not:
/// the fuel runs out, a listed child is not derived from `a`, or it has no
/// parent.
///
/// Proved on the extracted code: `walk_safe` (CapCoreWalkSafeRefinement.lean)
/// for any index; `walk_complete` (CapCoreWalkCompleteRefinement.lean) over a
/// well-formed one (`IdxOk`) when twice the slots plus two fits in a `usize`:
/// the walk then answers true, so `revoke` does not reach `IndexBroken`, and
/// it empties exactly the slots derived from `a`.
fn walk(tables: &mut [Table], a: SlotRef) -> bool {
    let slots = slot_count(tables);
    let mut fuel = slots.saturating_mul(2).saturating_add(2);
    let mut cur = a;
    let mut ok = true;
    let mut done = false;
    while !done {
        if fuel == 0 {
            ok = false;
            done = true;
        } else {
            fuel -= 1;
            match at(tables, cur).first {
                Some(child) => cur = child,
                None => {
                    if cur == a {
                        done = true;
                    } else if !derived(tables, cur, a, slots) {
                        ok = false;
                        done = true;
                    } else {
                        match parent(tables, cur) {
                            Some(p) => {
                                put(tables, cur, None);
                                cur = p;
                            }
                            None => {
                                ok = false;
                                done = true;
                            }
                        }
                    }
                }
            }
        }
    }
    ok
}

/// Whether following at most `bound` parent links from `x` reaches `a`.
fn derived(tables: &[Table], x: SlotRef, a: SlotRef, bound: usize) -> bool {
    let mut at = x;
    let mut left = bound;
    let mut found = false;
    let mut stop = false;
    while !stop && left > 0 {
        match parent(tables, at) {
            Some(y) => {
                if y == a {
                    found = true;
                    stop = true;
                } else {
                    at = y;
                }
            }
            None => stop = true,
        }
        left -= 1;
    }
    found
}

/// The parent of the capability at `x`, if `x` holds one that has one.
fn parent(tables: &[Table], x: SlotRef) -> Option<SlotRef> {
    match get(tables, x) {
        Some(k) => k.parent,
        None => None,
    }
}
