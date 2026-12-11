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
//! run the IPC rules of the core for the process of the thread, record the thread
//! that blocks, and name the thread a delivery wakes. `poll` tells a woken
//! thread how its call ended; `abandon` takes it out of a call it will not
//! finish. None of them sleeps or wakes: the kernel does, with the threads
//! these return.

use super::ipc::{self, Delivered, IpcError, Msg, Received, Sent, TState};
use super::life::Held;
use super::types::{Handle, Pid};
use super::waits::{Op, Refused};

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

/// The thread may make an endpoint call: its process holds the table and
/// it is one of the running pids of the process, and no other thread of the
/// process is inside one.
fn enter(h: &mut Held, group: Pid, key: usize, tid: Pid) -> Result<(), Refused> {
    if !h.owned(group, key) || !h.members[group as usize].contains(&tid) {
        return Err(Refused::Ipc(ipc::IpcError::NoCaller));
    }
    h.waits.reach(group);
    match h.waits.actor[group as usize] {
        Some(_) => Err(Refused::Busy),
        None => Ok(()),
    }
}

/// `send` (`call` false) or `call` of `msg` through `ep` by thread `tid`,
/// carrying the capability at `cap` unless it is 0.
pub fn send(h: &mut Held, group: Pid, key: usize, tid: Pid, ep: Handle, msg: Msg, call: bool, cap: Handle) -> Result<Went, Refused> {
    enter(h, group, key, tid)?;
    if cap != 0 {
        carry(h, group, ep, cap)?;
    }
    let sent = ipc::send(&h.tables, &mut h.ipc, &mut h.clock, group, ep, msg, call).map_err(Refused::Ipc)?;
    let wake = match sent {
        Sent::Delivered { to } => h.waits.thread(to),
        Sent::Blocked => None,
    };
    if !call && sent != Sent::Blocked {
        return Ok(Went { now: Now::Done(None), wake });
    }
    h.waits.actor[group as usize] = Some((tid, if call { Op::Call } else { Op::Send }));
    h.waits.taken[group as usize] = false;
    Ok(Went { now: Now::Wait, wake })
}

/// The capability at `cap` carried over `ep` into the slot named by the
/// receiver waiting longest, as `Formal.Cap.Step.transfer`: only to a
/// receiver already blocked, so a send carrying one never blocks with it.
/// The message follows in the same step, to that receiver; the clock has
/// room for both, so the transfer is never left without its message.
fn carry(h: &mut Held, group: Pid, ep: Handle, cap: Handle) -> Result<(), Refused> {
    if h.clock > u64::MAX - 2 {
        return Err(Refused::Ipc(IpcError::ClockExhausted));
    }
    let r = ipc::transfer(&mut h.tables, &h.ipc, &mut h.clock, group, ep, cap).map_err(Refused::Ipc)?;
    let land = match h.ipc.th[r as usize] {
        TState::RecvBlocked { land, .. } => land,
        _ => 0,
    };
    h.waits.reach(r);
    h.waits.landed[r as usize] = land;
    Ok(())
}

/// `receive` through `ep` by thread `tid`; a capability sent with the
/// message lands in the empty slot `land` (0 takes none).
pub fn receive(h: &mut Held, group: Pid, key: usize, tid: Pid, ep: Handle, land: Handle) -> Result<Went, Refused> {
    enter(h, group, key, tid)?;
    match ipc::receive(&h.tables, &mut h.ipc, &mut h.clock, group, ep, land).map_err(Refused::Ipc)? {
        Received::Took { from } => {
            let d = h.ipc.inbox[group as usize].take().map(|d| Got { d, landed: 0 });
            let mut wake = None;
            if h.ipc.th[from as usize] == TState::Running {
                h.waits.reach(from);
                h.waits.taken[from as usize] = true;
                wake = h.waits.thread(from);
            }
            Ok(Went { now: Now::Done(d), wake })
        }
        Received::Blocked => {
            h.waits.actor[group as usize] = Some((tid, Op::Receive));
            Ok(Went { now: Now::Wait, wake: None })
        }
    }
}

/// `reply` with `msg` to the call the process took; the thread of the caller.
pub fn reply(h: &mut Held, group: Pid, key: usize, msg: Msg) -> Result<Option<Pid>, Refused> {
    if !h.owned(group, key) {
        return Err(Refused::Ipc(ipc::IpcError::NoCaller));
    }
    let q = ipc::reply(&mut h.ipc, &mut h.clock, group, msg).map_err(Refused::Ipc)?;
    Ok(h.waits.thread(q))
}

/// How the blocked call of `tid` stands; a finished one is no longer recorded.
pub fn poll(h: &mut Held, group: Pid, key: usize, tid: Pid) -> Polled {
    let op = match h.waits.actor.get(group as usize).copied().flatten() {
        Some((t, op)) if t == tid && h.owned(group, key) => op,
        _ => return Polled::Cancelled,
    };
    let g = group as usize;
    if h.ipc.th[g] != TState::Running {
        return Polled::Pending;
    }
    let (taken, landed) = (h.waits.taken[g], h.waits.landed[g]);
    h.waits.clear(group);
    let got = match op {
        Op::Send if taken => return Polled::Done(None),
        Op::Send => None,
        Op::Call | Op::Receive => h.ipc.inbox[g].take(),
    };
    got.map_or(Polled::Cancelled, |d| Polled::Done(Some(Got { d, landed })))
}

/// Take `tid` out of the call it is inside, if it is: off its endpoint
/// queue, and a server it waits on owes it nothing. The process runs again.
pub fn abandon(h: &mut Held, group: Pid, tid: Pid) {
    if h.waits.thread(group) != Some(tid) {
        return;
    }
    let g = group as usize;
    match h.ipc.th[g] {
        TState::SendBlocked { ep, .. } | TState::RecvBlocked { ep, .. } => ipc::unlink(&mut h.ipc, ep, group),
        TState::ReplyWait { server } => {
            if h.ipc.reply_to.get(server as usize) == Some(&Some(group)) {
                h.ipc.reply_to[server as usize] = None;
            }
        }
        TState::Running => {}
    }
    h.ipc.th[g] = TState::Running;
    h.ipc.inbox[g] = None;
    h.waits.clear(group);
}

/// The threads inside an endpoint call whose process runs again, so that
/// a revoke or a process end that released them wakes them.
pub fn stirred(h: &Held) -> alloc::vec::Vec<Pid> {
    let mut out = alloc::vec::Vec::new();
    for (g, a) in h.waits.actor.iter().enumerate() {
        if let Some((t, _)) = a {
            if h.ipc.th.get(g) == Some(&TState::Running) {
                out.push(*t);
            }
        }
    }
    out
}

/// `tid` stops waiting (its deadline passed, or it is ending): its call as
/// `poll` finds it, then abandoned if still recorded, in one step, so a
/// delivery that landed after the thread last looked is returned, not lost.
pub fn give_up(h: &mut Held, group: Pid, key: usize, tid: Pid) -> Polled {
    let now = poll(h, group, key, tid);
    abandon(h, group, tid);
    now
}
