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

//! Who a send or receive meets: the endpoint behind a handle, and the
//! thread at the head of its queue.

use super::super::slot::{get, handle_ok, live};
use super::super::types::{Cap, Handle, Pid, SlotRef, Table, KIND_ENDPOINT};
use super::types::{Ipc, IpcError, Msg, TState};

/// The endpoint capability at `caller` handle `h`, holding `right`, for
/// an endpoint this table of queues has.
pub(super) fn endpoint(tables: &[Table], ipc: &Ipc, caller: Pid, h: Handle, right: u16) -> Result<Cap, IpcError> {
    if !live(tables, caller) {
        return Err(IpcError::NoCaller);
    }
    if !ipc.running(caller) {
        return Err(IpcError::NotRunning);
    }
    if !handle_ok(tables, caller, h) {
        return Err(IpcError::BadHandle);
    }
    let k = match get(tables, SlotRef { pid: caller, handle: h }) {
        Some(k) => k,
        None => return Err(IpcError::Empty),
    };
    if k.kind != KIND_ENDPOINT || k.object as usize >= ipc.queues.len() {
        return Err(IpcError::NotEndpoint);
    }
    if k.rights & right == 0 {
        return Err(IpcError::NoRight);
    }
    Ok(k)
}

/// The receiver waiting longest on `ep` and the slot it named for a
/// capability, left on its queue.
pub(super) fn peek_receiver(ipc: &Ipc, ep: u64) -> Option<(Pid, Handle)> {
    let r = ipc.queues[ep as usize].head?;
    match ipc.th[r as usize] {
        TState::RecvBlocked { land, .. } => Some((r, land)),
        _ => None,
    }
}

/// The receiver waiting longest on `ep`, taken off its queue.
pub(super) fn take_receiver(ipc: &mut Ipc, ep: u64) -> Option<Pid> {
    let r = ipc.queues[ep as usize].head?;
    match ipc.th[r as usize] {
        TState::RecvBlocked { .. } => Some(pop(ipc, ep)),
        _ => None,
    }
}

/// The sender waiting longest on `ep`, taken off its queue, with the badge,
/// message and call flag it waits to deliver.
pub(super) fn take_sender(ipc: &mut Ipc, ep: u64) -> Option<(Pid, u64, Msg, bool)> {
    let q = ipc.queues[ep as usize].head?;
    match ipc.th[q as usize] {
        TState::SendBlocked { badge, msg, call, .. } => Some((pop(ipc, ep), badge, msg, call)),
        _ => None,
    }
}

/// Put `p` at the tail of `ep` queue.
pub(super) fn push(ipc: &mut Ipc, ep: u64, p: Pid) {
    ipc.next[p as usize] = None;
    let qu = &mut ipc.queues[ep as usize];
    match qu.tail {
        Some(t) => ipc.next[t as usize] = Some(p),
        None => qu.head = Some(p),
    }
    ipc.queues[ep as usize].tail = Some(p);
}

/// Take the head of a queue known to be non-empty.
fn pop(ipc: &mut Ipc, ep: u64) -> Pid {
    let qu = ipc.queues[ep as usize];
    let h = qu.head.unwrap_or(0);
    let n = ipc.next[h as usize];
    ipc.next[h as usize] = None;
    ipc.queues[ep as usize].head = n;
    if n.is_none() {
        ipc.queues[ep as usize].tail = None;
    }
    h
}
