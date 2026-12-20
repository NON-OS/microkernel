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
//! One request and reply against the sockets capsule.

use nonos_libc::ipc_call;

use super::constants::{HDR_LEN, SOCKETS_MAGIC};
use super::error::SocketError;
use super::reply::status;

const CALL_TIMEOUT_MS: u64 = 2000;

pub(crate) fn call(port: u32, op: u16, body: &[u8], rx: &mut [u8]) -> Result<usize, SocketError> {
    call_t(port, op, body, rx, CALL_TIMEOUT_MS)
}

/// The reply is checked before it is believed: short frames, a wrong magic and
/// a non-zero status are all refused, so a caller never reads a body that the
/// service did not agree it was sending.
pub(crate) fn call_t(
    port: u32,
    op: u16,
    body: &[u8],
    rx: &mut [u8],
    timeout_ms: u64,
) -> Result<usize, SocketError> {
    let rc = call_raw(port, op, body, rx, timeout_ms)?;
    match status(rx, rc)? {
        0 => usize::try_from(rc).map_err(|_| SocketError::Protocol),
        _ => Err(SocketError::Refused),
    }
}

/// The request sent and the length of the reply the kernel gave, its frame
/// not yet read: `reply` reads it.
pub(crate) fn call_raw(
    port: u32,
    op: u16,
    body: &[u8],
    rx: &mut [u8],
    timeout_ms: u64,
) -> Result<i64, SocketError> {
    let mut tx = [0u8; 1536];
    let len = HDR_LEN.checked_add(body.len()).ok_or(SocketError::TooLarge)?;
    let body_len = u32::try_from(body.len()).map_err(|_| SocketError::TooLarge)?;
    let frame = tx.get_mut(..len).ok_or(SocketError::TooLarge)?;
    frame[0..4].copy_from_slice(&SOCKETS_MAGIC.to_le_bytes());
    frame[4..6].copy_from_slice(&1u16.to_le_bytes());
    frame[6..8].copy_from_slice(&op.to_le_bytes());
    frame[12..16].copy_from_slice(&1u32.to_le_bytes());
    frame[16..20].copy_from_slice(&body_len.to_le_bytes());
    frame[HDR_LEN..].copy_from_slice(body);
    Ok(ipc_call(u64::from(port), frame, rx, timeout_ms))
}
