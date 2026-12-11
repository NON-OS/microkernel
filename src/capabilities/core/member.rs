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

//! The members of a process: the pids of it still running, the leader and each
//! thread that joined. Its table closes when the last one leaves, and a
//! thread that leaves inside an endpoint call or a notification wait is
//! taken out of it first.

use super::life::{close, Held};
use super::rendezvous::abandon;
use super::types::Pid;

/// Thread `tid` joins the process `key` whose table is at `group`: it acts
/// on that table, with IPC state of its own.
pub fn join(h: &mut Held, group: Pid, key: usize, tid: Pid) {
    if h.owned(group, key) && !h.members[group as usize].contains(&tid) {
        h.members[group as usize].push(tid);
        h.ipc.reset(tid);
        h.ipc.space[tid as usize] = group;
        h.waits.reach(tid);
        h.waits.clear(tid);
    }
}

/// Thread `tid` of the process `key` (table at `group`) ends; when it is
/// the last, the table closes. The leader may end first: the process runs
/// on in its threads, as a process outlives its main thread. A thread that
/// already left, or a stale call after reuse, does nothing. True when the
/// table closed.
pub fn leave(h: &mut Held, group: Pid, key: usize, tid: Pid) -> bool {
    if !h.owned(group, key) {
        return false;
    }
    if !h.members[group as usize].contains(&tid) {
        return false;
    }
    h.members[group as usize].retain(|&t| t != tid);
    abandon(h, tid);
    h.waits.unlist(tid);
    // The thread has ended. The pid of the leader still keys the table for the
    // threads left, but the leader acts on it no more.
    h.ipc.reset(tid);
    h.ipc.space[tid as usize] = super::ipc::NO_TABLE;
    if !h.members[group as usize].is_empty() {
        return false;
    }
    close(h, group, key);
    true
}
