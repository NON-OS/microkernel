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


//! `Copy` and `Mint`: a derived capability, never stronger than its source.
//! Rights only shrink, a badge is set at most once and only on an endpoint
//! or a notification, and the copy records the
//! source as its parent so a revoke of the source reaches it.

use super::slot::{admits, get, handle_ok, put};
use super::types::{Cap, CapError, Handle, Pid, SlotRef, Table, KIND_ENDPOINT, KIND_NOTIFICATION};

/// Derive from `src` into the empty `dst`, both in `caller` table.
/// `badge` is `None` for Copy, which keeps the badge of the source.
pub(super) fn derive(
    tables: &mut [Table],
    clock: &mut u64,
    caller: Pid,
    src: Handle,
    dst: Handle,
    rights: u16,
    badge: Option<u64>,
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
    if rights & !k.rights != 0 {
        return Err(CapError::RightsGrow);
    }
    let badge = match badge {
        None => k.badge,
        Some(b) => {
            if k.kind != KIND_ENDPOINT && k.kind != KIND_NOTIFICATION {
                return Err(CapError::NotMintable);
            }
            if k.badge != 0 {
                return Err(CapError::AlreadyBadged);
            }
            b
        }
    };
    let next = match clock.checked_add(1) {
        Some(n) => n,
        None => return Err(CapError::ClockExhausted),
    };
    let derived = Cap { rights, badge, parent: Some(from), born: *clock, ..k };
    put(tables, to, Some(derived));
    *clock = next;
    Ok(())
}
