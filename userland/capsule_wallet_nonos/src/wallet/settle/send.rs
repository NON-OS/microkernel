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

//! One ASYNC frame to settle port (v1.4.53): the registry pid of the settle, the
//! only sender whose answer is believed, once it is sent.

use nonos_libc::{ipc_send, slice::service::service_lookup_into};
use nonos_payment_proto::{EAGAIN, EINVAL};
use nonos_settle_proto::{request_async, SERVICE};

/// Who asked: a dispute or refund steps, the landed rows' reads, or a
/// publisher transaction steps and the reads of the publish screen.
pub const ESCROW: u8 = 1;
pub const LANDED: u8 = 2;
pub const PUBLISHER: u8 = 3;

pub(super) fn send(op: u16, id: u32, body: &[u8]) -> Result<u32, i32> {
    let (mut port, mut pid) = (0u32, 0u32);
    if service_lookup_into(SERVICE.as_ref(), Some(&mut port), Some(&mut pid)) != 0 || pid == 0 {
        return Err(EAGAIN);
    }
    let tx = request_async(op, id, body).ok_or(EINVAL)?;
    match ipc_send(port as u64, tx.as_ref()) {
        n if n < 0 => Err(EAGAIN),
        _ => Ok(pid),
    }
}
