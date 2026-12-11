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
