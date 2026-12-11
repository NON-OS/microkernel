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
//! Notifications for a thread: `signal` ORs bits in and names the threads
//! waiting on the notification; `wait` takes the bits, and with none
//! pending lists the thread to be woken by the next signal.

use alloc::vec::Vec;

use super::ipc::{self, ix};
use super::life::Held;
use super::types::{Handle, Pid};
use super::waits::Refused;

fn object(h: &Held, group: Pid, n: Handle) -> usize {
    h.tables[group as usize].slots.get(n as usize).copied().flatten().map_or(0, |k| ix(k.object))
}

/// `signal` `bits` on the notification at `n`; the threads to wake.
pub fn signal(h: &mut Held, group: Pid, key: usize, n: Handle, bits: u64) -> Result<Vec<Pid>, Refused> {
    if !h.owned(group, key) {
        return Err(Refused::Ipc(ipc::IpcError::NoCaller));
    }
    ipc::signal(&h.tables, &h.ipc, &mut h.notes, &mut h.clock, group, n, bits).map_err(Refused::Ipc)?;
    let i = object(h, group, n);
    Ok(h.waits.take_note(i))
}

/// `wait` on the notification at `n` by thread `tid`: the pending bits,
/// cleared. With none pending and `list` set, `tid` is listed for the
/// next signal on it.
pub fn wait(h: &mut Held, group: Pid, key: usize, tid: Pid, n: Handle, list: bool) -> Result<u64, Refused> {
    if !h.owned(group, key) || !h.members[group as usize].contains(&tid) {
        return Err(Refused::Ipc(ipc::IpcError::NoCaller));
    }
    let bits = ipc::wait(&h.tables, &h.ipc, &mut h.notes, &mut h.clock, group, n).map_err(Refused::Ipc)?;
    if bits == 0 && list {
        let i = object(h, group, n);
        h.waits.list(i, tid);
    }
    Ok(bits)
}
