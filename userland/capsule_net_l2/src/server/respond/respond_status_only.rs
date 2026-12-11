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

//! `respond_status_only`: a net.l2 reply with an errno and no body.

use super::respond;

pub fn respond_status_only(
    sender_pid: u32,
    op: u16,
    errno: u16,
    request_id: u32,
    tx: &mut [u8],
) -> i64 {
    respond(sender_pid, op, errno, request_id, 0, tx)
}
