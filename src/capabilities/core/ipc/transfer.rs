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

//! `transfer`: a capability carried over an endpoint into the receiver
//! table, as `Formal.Cap.Step.transfer`. The only way a capability
//! reaches another process.

use super::super::slot::{admits, get, handle_ok, put};
use super::super::types::{Cap, Handle, Pid, SlotRef, Table};
use super::meet::{endpoint, peek_receiver};
use super::rule::tick;
use super::types::{Ipc, IpcError, RIGHT_GRANT, RIGHT_SEND};

/// Carry the capability at `caller` handle `src` over the endpoint at
/// handle `ep`, which the caller holds with Send and Grant, into the slot
/// the receiver waiting longest on it named. The copy is derived from
/// `src`: the same object, rights and badge, `src` its parent, born now.
/// The receiver stays blocked, to be handed the message by the send that
/// follows. Refused, changing nothing, with no receiver waiting or nowhere
/// for the capability to land.
pub fn transfer(tables: &mut [Table], ipc: &Ipc, clock: &mut u64, caller: Pid, ep: Handle, src: Handle) -> Result<Pid, IpcError> {
    let e = endpoint(tables, ipc, caller, ep, RIGHT_SEND)?;
    if e.rights & RIGHT_GRANT == 0 {
        return Err(IpcError::NoRight);
    }
    let s = ipc.space_of(caller);
    if !handle_ok(tables, s, src) {
        return Err(IpcError::BadHandle);
    }
    let from = SlotRef { pid: s, handle: src };
    let k = match get(tables, from) {
        Some(k) => k,
        None => return Err(IpcError::Empty),
    };
    let (r, land) = peek_receiver(ipc, e.object).ok_or(IpcError::NoReceiver)?;
    let rs = ipc.space_of(r);
    let to = SlotRef { pid: rs, handle: land };
    if land == 0 || !handle_ok(tables, rs, land) || get(tables, to).is_some() || !admits(tables, rs, k.class) {
        return Err(IpcError::NoLanding);
    }
    let next = tick(clock)?;
    put(tables, to, Some(Cap { parent: Some(from), born: *clock, ..k }));
    *clock = next;
    Ok(r)
}
