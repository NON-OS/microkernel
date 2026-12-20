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
//! The reply frame of net.sockets, read before it is believed: a short
//! frame or a wrong magic is refused before its status is looked at.

use super::constants::{E_RX_EMPTY, HDR_LEN, SOCKETS_MAGIC};
use super::error::SocketError;

/// The status of a reply of `rc` bytes in `rx`, once its frame holds.
pub(crate) fn status(rx: &[u8], rc: i64) -> Result<u16, SocketError> {
    let head = usize::try_from(rc)
        .ok()
        .filter(|n| *n >= HDR_LEN)
        .and_then(|_| rx.get(..HDR_LEN))
        .ok_or(SocketError::Protocol)?;
    if u32::from_le_bytes([head[0], head[1], head[2], head[3]]) != SOCKETS_MAGIC {
        return Err(SocketError::Protocol);
    }
    Ok(u16::from_le_bytes([head[8], head[9]]))
}

/// The bytes a RECV reply of `rc` bytes in `rx` carries, copied into `out`.
/// net.sockets answers an open stream with nothing queued E_RX_EMPTY, which
/// is zero here as it always was to callers; any other failure is refused.
pub(crate) fn recv_reply(rx: &[u8], rc: i64, out: &mut [u8]) -> Result<usize, SocketError> {
    match status(rx, rc)? {
        0 => {}
        E_RX_EMPTY => return Ok(0),
        _ => return Err(SocketError::Refused),
    }
    let arrived = usize::try_from(rc).map_or(0, |n| n.min(rx.len())).saturating_sub(HDR_LEN);
    // The header states the payload length. Trust the smaller of what it
    // claims, what actually arrived, and what the caller has room for.
    let len = rx.get(16..HDR_LEN).and_then(|b| <[u8; 4]>::try_from(b).ok());
    let claimed = len
        .and_then(|b| usize::try_from(u32::from_le_bytes(b)).ok())
        .ok_or(SocketError::Protocol)?;
    let take = claimed.min(arrived).min(out.len());
    let body = rx.get(HDR_LEN..HDR_LEN + take).ok_or(SocketError::Protocol)?;
    out[..take].copy_from_slice(body);
    Ok(take)
}
