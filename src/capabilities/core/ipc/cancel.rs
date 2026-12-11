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

//! `cancel_gone`: after a revoke, a thread blocked through a slot it
//! cleared runs again, as `Formal.Cap.cancelGone` states.

use super::super::slot::get;
use super::super::types::{Pid, SlotRef, Table};
use super::types::{ix, Ipc, TState};

/// Wake every thread blocked in send or receive through a slot that no
/// longer holds a capability, taking it off the queue of its endpoint. Every
/// other thread is left as it was. Returns how many were woken.
pub fn cancel_gone(tables: &[Table], ipc: &mut Ipc) -> usize {
    let mut woken = 0;
    let mut p = 0;
    while p < ipc.th.len() {
        let through = match ipc.th[p] {
            TState::SendBlocked { ep, h, .. } | TState::RecvBlocked { ep, h, .. } => Some((ep, h)),
            _ => None,
        };
        if let Some((ep, h)) = through {
            if get(tables, SlotRef { pid: ipc.space_of(p as Pid), handle: h }).is_none() {
                unlink(ipc, ep, p as Pid);
                ipc.th[p] = TState::Running;
                woken += 1;
            }
        }
        p += 1;
    }
    woken
}

/// Take `p` off `ep` queue, wherever it stands in it.
pub fn unlink(ipc: &mut Ipc, ep: u64, p: Pid) {
    if ix(ep) >= ipc.queues.len() {
        return;
    }
    let mut prev: Option<Pid> = None;
    let mut at = ipc.queues[ix(ep)].head;
    while let Some(x) = at {
        if x == p {
            let after = ipc.next[x as usize];
            match prev {
                Some(b) => ipc.next[b as usize] = after,
                None => ipc.queues[ix(ep)].head = after,
            }
            if ipc.queues[ix(ep)].tail == Some(x) {
                ipc.queues[ix(ep)].tail = prev;
            }
            ipc.next[x as usize] = None;
            return;
        }
        prev = at;
        at = ipc.next[x as usize];
    }
}
