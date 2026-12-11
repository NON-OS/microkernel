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
//! Endpoint calls for a thread: `send`, `call`, `receive` and `reply`
//! run the IPC rules of the core for the thread, on the table of its process, record
//! the thread that blocks, and name the thread a delivery wakes. Each
//! thread has its own IPC state: threads of one process block, send and
//! receive at once. `poll` tells a woken
//! thread how its call ended; `abandon` takes it out of a call it will not
//! finish. None of them sleeps or wakes: the kernel does, with the threads
//! these return.

use super::ipc::{self, Delivered, IpcError, Msg, Received, Sent, TState};
use super::life::Held;
use super::types::{Handle, Pid};
use super::waits::{Op, Refused};

pub use super::outcome::{abandon, give_up, poll, stirred};

/// How the call stands for its thread, and the thread to wake, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Went {
    pub now: Now,
    pub wake: Option<Pid>,
}

/// A message handed to a thread, and the slot of its table where the
/// capability carried with it landed (0 for none).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Got {
    pub d: Delivered,
    pub landed: Handle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Now {
    /// Finished: the message received or the reply, None for a send.
    Done(Option<Got>),
    /// Blocked: sleep, then `poll`.
    Wait,
}

/// How a blocked call stands when its thread looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Polled {
    Pending,
    Done(Option<Got>),
    /// Ended without a delivery: its capability was revoked, or the
    /// process that owed the reply ended.
    Cancelled,
}

/// The thread may make an endpoint call: its process holds the table, it
/// is one of the running pids of the process, and it is inside no other call.
pub(super) fn enter(h: &mut Held, group: Pid, key: usize, tid: Pid) -> Result<(), Refused> {
    if !h.owned(group, key) || !h.members[group as usize].contains(&tid) {
        return Err(Refused::Ipc(ipc::IpcError::NoCaller));
    }
    h.waits.reach(tid);
    h.ipc.reach(tid);
    match h.waits.actor[tid as usize] {
        Some(_) => Err(Refused::Busy),
        None => Ok(()),
    }
}

/// `send` (`call` false) or `call` of `msg` through `ep` by thread `tid`,
/// carrying the capability at `cap` unless it is 0.
pub fn send(h: &mut Held, group: Pid, key: usize, tid: Pid, ep: Handle, msg: Msg, call: bool, cap: Handle) -> Result<Went, Refused> {
    enter(h, group, key, tid)?;
    let carried = if cap != 0 { Some(carry(h, tid, ep, cap)?) } else { None };
    let sent = ipc::send(&h.tables, &mut h.ipc, &mut h.clock, tid, ep, msg, call).map_err(Refused::Ipc)?;
    /*
     * A carried capability and its message reach one receiver: transfer
     * peeked the head of the queue of the endpoint and the send takes it, in the
     * same step under the lock of the core, and the checks of the send are the ones
     * transfer passed. A later edit that broke this would hand the message
     * to one thread and the capability to another.
     */
    if let Some(r) = carried {
        debug_assert_eq!(sent, Sent::Delivered { to: r }, "a carried capability's message went elsewhere");
    }
    let wake = match sent {
        Sent::Delivered { to } => h.waits.thread(to),
        Sent::Blocked => None,
    };
    if !call && sent != Sent::Blocked {
        return Ok(Went { now: Now::Done(None), wake });
    }
    h.waits.actor[tid as usize] = Some((tid, if call { Op::Call } else { Op::Send }));
    h.waits.taken[tid as usize] = false;
    Ok(Went { now: Now::Wait, wake })
}

/// The capability at `cap` carried over `ep` into the slot named by the
/// receiver waiting longest, as `Formal.Cap.Step.transfer`: only to a
/// receiver already blocked, so a send carrying one never blocks with it.
/// The message follows in the same step, to that receiver; the clock has
/// room for both, so the transfer is never left without its message.
/// Returns the receiver, the one the message must reach.
fn carry(h: &mut Held, tid: Pid, ep: Handle, cap: Handle) -> Result<Pid, Refused> {
    if h.clock > u64::MAX - 2 {
        return Err(Refused::Ipc(IpcError::ClockExhausted));
    }
    let r = ipc::transfer(&mut h.tables, &h.ipc, &mut h.clock, tid, ep, cap).map_err(Refused::Ipc)?;
    let land = match h.ipc.th[r as usize] {
        TState::RecvBlocked { land, .. } => land,
        _ => 0,
    };
    h.waits.reach(r);
    h.waits.landed[r as usize] = land;
    Ok(r)
}

/// `receive` through `ep` by thread `tid`; a capability sent with the
/// message lands in the empty slot `land` (0 takes none).
pub fn receive(h: &mut Held, group: Pid, key: usize, tid: Pid, ep: Handle, land: Handle) -> Result<Went, Refused> {
    enter(h, group, key, tid)?;
    match ipc::receive(&h.tables, &mut h.ipc, &mut h.clock, tid, ep, land).map_err(Refused::Ipc)? {
        Received::Took { from } => {
            let d = h.ipc.inbox[tid as usize].take().map(|d| Got { d, landed: 0 });
            let mut wake = None;
            if h.ipc.th[from as usize] == TState::Running {
                h.waits.reach(from);
                h.waits.taken[from as usize] = true;
                wake = h.waits.thread(from);
            }
            Ok(Went { now: Now::Done(d), wake })
        }
        Received::Blocked => {
            h.waits.actor[tid as usize] = Some((tid, Op::Receive));
            Ok(Went { now: Now::Wait, wake: None })
        }
    }
}

/// `reply` with `msg` to the call thread `tid` took; the thread of the caller.
pub fn reply(h: &mut Held, group: Pid, key: usize, tid: Pid, msg: Msg) -> Result<Option<Pid>, Refused> {
    enter(h, group, key, tid)?;
    let q = ipc::reply(&mut h.ipc, &mut h.clock, tid, msg).map_err(Refused::Ipc)?;
    Ok(h.waits.thread(q))
}
