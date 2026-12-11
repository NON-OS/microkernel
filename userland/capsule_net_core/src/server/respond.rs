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

//! Reply framing: `reply` answers the current call of the sender, `reply_to` a held
//! call by its kernel id, both with the 20-byte header carrying errno.

use nonos_libc::ipc::ipc_reply_to;
use nonos_libc::ipc_reply;

use super::parse_req::HDR_LEN;

/// Answer the request `sender_pid` sent last, as it is being handled.
pub fn reply(
    sender_pid: u32,
    magic: u32,
    op: u16,
    errno: u16,
    request_id: u32,
    body: &[u8],
    tx: &mut [u8],
) -> i64 {
    let n = frame(magic, op, errno, request_id, body, tx);
    ipc_reply(sender_pid, &tx[..n])
}

/// Answer a request held past its turn by the id of the kernel for it, `ipc`
/// (receive.rs): that call and no other. A call that gave up meanwhile
/// is ETIMEDOUT and gets nothing; an `ipc` of 0 names none.
pub fn reply_to(
    ipc: u64,
    (magic, op): (u32, u16),
    errno: u16,
    request_id: u32,
    body: &[u8],
    tx: &mut [u8],
) -> i64 {
    let n = frame(magic, op, errno, request_id, body, tx);
    ipc_reply_to(ipc, &tx[..n])
}

fn frame(magic: u32, op: u16, errno: u16, request_id: u32, body: &[u8], tx: &mut [u8]) -> usize {
    tx[0..4].copy_from_slice(&magic.to_le_bytes());
    tx[4..6].copy_from_slice(&1u16.to_le_bytes());
    tx[6..8].copy_from_slice(&op.to_le_bytes());
    tx[8..10].copy_from_slice(&errno.to_le_bytes());
    tx[10..12].fill(0);
    tx[12..16].copy_from_slice(&request_id.to_le_bytes());
    tx[16..20].copy_from_slice(&(body.len() as u32).to_le_bytes());
    tx[HDR_LEN..HDR_LEN + body.len()].copy_from_slice(body);
    HDR_LEN + body.len()
}
