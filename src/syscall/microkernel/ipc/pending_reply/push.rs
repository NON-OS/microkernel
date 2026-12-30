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

//! `push` queues a caller awaiting the reply of a server, refusing with
//! `Refused::Gone` for a dead server or `Refused::Busy` when the caller
//! already holds its share of the places of the server, none of them a
//! call that gave up (reclaim.rs).

use alloc::string::String;

use super::entry::Entry;
use super::reclaim::reclaim;
use super::share::admits;
use super::state::PENDING;

/// Why a call could not be queued for its reply.
pub(in crate::syscall::microkernel::ipc) enum Refused {
    /// The caller already holds its share of the places of the server.
    Busy,
    /// The server is dead: no reply will come.
    Gone,
}

pub(in crate::syscall::microkernel::ipc) fn push(
    server_pid: u32,
    caller_pid: u32,
    caller_inbox: String,
    token: u64,
) -> Result<(), Refused> {
    // Read before PENDING is taken: the clock is not called under the table.
    let now = crate::time::timestamp_millis();
    let mut map = PENDING.lock();
    if super::abandoned::gone(server_pid) {
        return Err(Refused::Gone);
    }
    let queue = &mut map.entry(server_pid).or_default().calls;
    let mine = queue.iter().filter(|e| e.pid == caller_pid).count();
    if !admits(queue.len(), mine) {
        if let Some(at) = reclaim(queue.iter().map(|e| (e.pid, e.given_up)), caller_pid) {
            queue.remove(at);
        }
    }
    let mine = queue.iter().filter(|e| e.pid == caller_pid).count();
    if admits(queue.len(), mine) {
        let request = super::request_ids::next(server_pid);
        let mut entry = Entry::new(caller_pid, caller_inbox, token, request);
        entry.queued_ms = now;
        queue.push_back(entry);
        Ok(())
    } else {
        Err(Refused::Busy)
    }
}
