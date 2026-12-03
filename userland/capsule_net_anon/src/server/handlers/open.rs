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

//! Opening a stream on behalf of a caller.

use crate::circuit::Isolation;
use crate::manager::Manager;
use crate::protocol::E_BAD_LEN;

use super::opened::opened;

/// Request body: port as two bytes, then the host. The stream is isolated
/// by the sender's pid alone.
pub fn open(state: &mut Manager, sender: u32, body: &[u8], now: u64, tx: &mut [u8]) -> (u16, u32) {
    if body.len() < 3 {
        return (E_BAD_LEN, 0);
    }
    let port = u16::from_le_bytes([body[0], body[1]]);
    let iso = Isolation::of_pid(super::super::caller_group::group(sender));
    opened(state, sender, iso, port, &body[2..], now, tx)
}

/// Request body: port as two bytes, the tag's length as one, the tag, then
/// the host. The stream is isolated by the sender's pid and the tag.
pub fn open_tagged(
    state: &mut Manager,
    sender: u32,
    body: &[u8],
    now: u64,
    tx: &mut [u8],
) -> (u16, u32) {
    let (Some(port), Some(&n)) = (body.get(..2), body.get(2)) else {
        return (E_BAD_LEN, 0);
    };
    let Some(tag) = body.get(3..3 + n as usize) else {
        return (E_BAD_LEN, 0);
    };
    let host = &body[3 + n as usize..];
    if host.is_empty() {
        return (E_BAD_LEN, 0);
    }
    let iso = crate::server::isolation_tag::key(super::super::caller_group::group(sender), tag);
    opened(state, sender, iso, u16::from_le_bytes([port[0], port[1]]), host, now, tx)
}
