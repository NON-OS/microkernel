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

//! How an endpoint call ends for its thread: `poll` reads it, `abandon`
//! takes the thread out of a call it will not finish, `give_up` does both
//! in one step, and `stirred` names the threads a release let run again.

use super::ipc::{self, TState};
use super::life::Held;
use super::rendezvous::{Got, Polled};
use super::types::Pid;
use super::waits::Op;

/// How the blocked call of `tid` stands; a finished one is no longer recorded.
pub fn poll(h: &mut Held, group: Pid, key: usize, tid: Pid) -> Polled {
    let op = match h.waits.actor.get(tid as usize).copied().flatten() {
        Some((_, op)) if h.owned(group, key) && h.ipc.space_of(tid) == group => op,
        _ => return Polled::Cancelled,
    };
    let t = tid as usize;
    if h.ipc.th[t] != TState::Running {
        return Polled::Pending;
    }
    let (taken, landed) = (h.waits.taken[t], h.waits.landed[t]);
    h.waits.clear(tid);
    let got = match op {
        Op::Send if taken => return Polled::Done(None),
        Op::Send => None,
        Op::Call | Op::Receive => h.ipc.inbox[t].take(),
    };
    got.map_or(Polled::Cancelled, |d| Polled::Done(Some(Got { d, landed })))
}

/// Take `tid` out of what it is inside: off the queue of its endpoint, the reply
/// it waited for owed it no longer, and a caller whose call it took and
/// never answered released, to find its call cancelled. It runs again.
pub fn abandon(h: &mut Held, tid: Pid) {
    let t = tid as usize;
    if t >= h.ipc.th.len() {
        return;
    }
    match h.ipc.th[t] {
        TState::SendBlocked { ep, .. } | TState::RecvBlocked { ep, .. } => {
            ipc::unlink(&mut h.ipc, ep, tid)
        }
        TState::ReplyWait { server } => {
            if h.ipc.reply_to.get(server as usize) == Some(&Some(tid)) {
                h.ipc.reply_to[server as usize] = None;
            }
        }
        TState::Running => {}
    }
    if let Some(c) = h.ipc.reply_to[t].take() {
        h.ipc.th[c as usize] = TState::Running;
    }
    h.ipc.th[t] = TState::Running;
    h.ipc.inbox[t] = None;
    h.waits.clear(tid);
}

/// The threads inside an endpoint call that run again, so that a revoke or
/// an end that released them wakes them.
pub fn stirred(h: &Held) -> alloc::vec::Vec<Pid> {
    let mut out = alloc::vec::Vec::new();
    let mut t = 0;
    while t < h.waits.actor.len() {
        if h.waits.actor[t].is_some() && t < h.ipc.th.len() {
            if let TState::Running = h.ipc.th[t] {
                out.push(t as Pid);
            }
        }
        t += 1;
    }
    out
}

/// `tid` stops waiting (its deadline passed, or it is ending): its call as
/// `poll` finds it, then abandoned, in one step, so a delivery that landed
/// after the thread last looked is returned, not lost.
pub fn give_up(h: &mut Held, group: Pid, key: usize, tid: Pid) -> Polled {
    let now = poll(h, group, key, tid);
    if h.waits.thread(tid).is_some() {
        abandon(h, tid);
    }
    now
}
