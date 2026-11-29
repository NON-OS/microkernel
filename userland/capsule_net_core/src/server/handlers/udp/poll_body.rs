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

//! The body of a UDP POLL, decoded on its own so net_core_proofs can fuzz it
//! with any bytes a caller can send.

use crate::protocol::udp::E_BAD_LEN;

/// The bound port the caller asks about: the body's first two bytes, little
/// endian. Bytes after them are ignored, as RECV ignores them.
pub fn poll_port(body: &[u8]) -> Result<u16, u16> {
    match body.get(..2) {
        Some(b) => Ok(u16::from_le_bytes([b[0], b[1]])),
        None => Err(E_BAD_LEN),
    }
}
