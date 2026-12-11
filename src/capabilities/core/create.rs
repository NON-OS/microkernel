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
//! Object creation, as `Formal.Cap.Step.create`: a new object and the root
//! capability to it, full rights, no badge, no parent, born now, in an
//! empty slot of the table of the caller that its class mask admits. The
//! the id of the object is chosen by the caller of `create` and is fresh: no slot
//! in any table names it (`core::objects`).

use super::slot::{admits, get, handle_ok, live, put};
use super::types::{Cap, CapError, Handle, Pid, SlotRef, Table};

/// Whether a root capability of class `class` may land in `caller`
/// slot `dst`; the error `create` would return, checked without a write.
pub fn lands(tables: &[Table], caller: Pid, dst: Handle, class: u8) -> Result<(), CapError> {
    if !live(tables, caller) {
        return Err(CapError::NoCaller);
    }
    if !handle_ok(tables, caller, dst) {
        return Err(CapError::BadHandle);
    }
    if get(tables, SlotRef { pid: caller, handle: dst }).is_some() {
        return Err(CapError::Occupied);
    }
    if !admits(tables, caller, class) {
        return Err(CapError::ClassDenied);
    }
    Ok(())
}

/// The root capability to the new object `object` of `kind` and `class`,
/// with `rights`, into `caller` empty slot `dst`. A refused call
/// changes nothing.
pub fn create(
    tables: &mut [Table],
    clock: &mut u64,
    caller: Pid,
    dst: Handle,
    object: u64,
    kind: u8,
    class: u8,
    rights: u16,
) -> Result<(), CapError> {
    lands(tables, caller, dst, class)?;
    let next = match clock.checked_add(1) {
        Some(n) => n,
        None => return Err(CapError::ClockExhausted),
    };
    let root = Cap { object, kind, class, rights, badge: 0, parent: None, born: *clock };
    put(tables, SlotRef { pid: caller, handle: dst }, Some(root));
    *clock = next;
    Ok(())
}
