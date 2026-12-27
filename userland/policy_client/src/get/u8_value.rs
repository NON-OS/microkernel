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

//! An enumerated or bounded field.

use nonos_policy_proto::{Field, IPC_PAYLOAD_MAX, KIND_U8, OP_GET};

use crate::call::{call, call_within};

/// The stored value, or `None` if the store did not answer with one byte.
pub fn get_u8(port: u32, field: Field) -> Option<u8> {
    let mut rx = [0u8; IPC_PAYLOAD_MAX];
    let reply = call(port, OP_GET, field as u32, KIND_U8, &mut rx)?;
    one_byte(&reply, field)
}

/// `get_u8`, waiting at most `timeout_ms`, for a caller that asks on a key
/// press and must not hold the key back.
pub fn get_u8_within(port: u32, field: Field, timeout_ms: u64) -> Option<u8> {
    let mut rx = [0u8; IPC_PAYLOAD_MAX];
    let reply = call_within(port, OP_GET, field as u32, KIND_U8, &mut rx, timeout_ms)?;
    one_byte(&reply, field)
}

fn one_byte(reply: &crate::call::Reply<'_>, field: Field) -> Option<u8> {
    if reply.header.kind != KIND_U8 || reply.header.field != field as u32 {
        return None;
    }
    reply.payload.first().copied()
}
