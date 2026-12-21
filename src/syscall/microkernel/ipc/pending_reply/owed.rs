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

//! Whether a server is serving a call of a given pid now, read from
//! PENDING alone (served.rs): the binding of a broker to the parent it
//! names, which a pid handed out again cannot meet.

use super::served::served_call;
use super::state::PENDING;

/// When the request `server_pid` took last was queued, while it is a call
/// of `caller` still owed its reply.
pub(crate) fn serving_now(server_pid: u32, caller: u32) -> Option<u64> {
    served_call(&PENDING.lock(), server_pid, caller)
}
