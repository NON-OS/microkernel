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

//! `remove_latest` strips the newest pending entry for the inbox of a caller, as
//! the failed-send path must, leaving any older reply still owed to it.

use super::state::PENDING;

/// Remove the newest entry for `caller_inbox`. The failed-send path must strip
/// the entry it just pushed and only that one: this caller may still be owed an
/// older reply from an earlier timed-out call, and taking the older entry shifts
/// the whole FIFO of the server onto the wrong callers.
pub(in crate::syscall::microkernel::ipc) fn remove_latest(server_pid: u32, caller_inbox: &str) {
    let mut map = PENDING.lock();
    let Some(queue) = map.get_mut(&server_pid) else { return };
    if let Some(pos) = queue.calls.iter().rposition(|e| e.inbox == caller_inbox) {
        queue.calls.remove(pos);
    }
    super::queue::drop_if_empty(&mut map, server_pid);
}
