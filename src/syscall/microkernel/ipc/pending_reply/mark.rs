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

//! A request the server has dequeued: its token recorded as `served` of
//! the queue of that exact server, and its pending entry marked
//! (served.rs), so a reply can answer it and nothing still in the inbox.
//! Called at every place the receive of a server takes a message
//! (recv_take.rs, recv_from_drain.rs), after the message has left the
//! inbox and with no lock held; scripts/check_pending_order.py holds that.

use super::served::dequeued;
use super::state::PENDING;

/// `server_pid` dequeued the request carrying `token`: its request id,
/// or 0 when no call is owed a reply. A message no call is owed (a kernel
/// sender, token 0) still sets `served` to 0 in the same hold, so a
/// reply after it answers no earlier call.
pub(crate) fn mark_served(server_pid: u32, token: u64) -> u64 {
    dequeued(&mut PENDING.lock(), server_pid, token)
}
