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
//! Receiving from a connected socket.

extern crate alloc;

use alloc::vec;

use super::super::call::call_raw;
use super::super::constants::{HDR_LEN, OP_RECV};
use super::super::error::SocketError;
use super::super::reply::recv_reply;

const RECV_TIMEOUT_MS: u64 = 200;

/// Read what has arrived, up to the length of `out`. Zero means nothing was
/// ready within the timeout, which is not the same as the peer closing.
pub fn recv(port: u32, handle: u32, out: &mut [u8]) -> Result<usize, SocketError> {
    let mut rx = vec![0u8; out.len().saturating_add(HDR_LEN)];
    let rc = call_raw(port, OP_RECV, &handle.to_le_bytes(), &mut rx, RECV_TIMEOUT_MS)?;
    recv_reply(&rx, rc, out)
}
