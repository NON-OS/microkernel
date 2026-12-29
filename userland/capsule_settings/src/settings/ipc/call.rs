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

use nonos_libc::ipc_call;
use nonos_policy_proto::{IPC_PAYLOAD_MAX, OP_SET};

use super::error::IpcError;
use super::exchange::exchange;
pub use super::exchange::Reply;
use super::timeout::REPLY_TIMEOUT_MS;

pub fn call<'a>(
    port: u32,
    op: u16,
    field: u32,
    kind: u8,
    req_payload: &[u8],
    rx: &'a mut [u8; IPC_PAYLOAD_MAX],
) -> Result<Reply<'a>, IpcError> {
    let send = |tx: &[u8], rx: &mut [u8]| ipc_call(port as u64, tx, rx, REPLY_TIMEOUT_MS);
    let reply = exchange((op, field, kind), req_payload, rx, send)?;
    if op == OP_SET {
        super::notify_shell::notify_applied();
    }
    Ok(reply)
}
