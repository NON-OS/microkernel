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

//! The IPC peer list of a v4 manifest: a count, then each service name as
//! a length and its bytes. Every name is UTF-8, 1 to 48 bytes, and named
//! once (INT-2026-001).

extern crate alloc;

use alloc::vec::Vec;

use super::super::cursor::Cursor;
use super::super::error::ManifestDecodeError;
use super::super::schema::{PeerName, MAX_ENDPOINT_NAME_LEN, MAX_IPC_PEERS};

pub(super) fn decode(c: &mut Cursor<'_>) -> Result<Vec<PeerName>, ManifestDecodeError> {
    let count = c.u8()? as usize;
    if count > MAX_IPC_PEERS {
        return Err(ManifestDecodeError::PeerCount);
    }
    let mut peers: Vec<PeerName> = Vec::with_capacity(count);
    for _ in 0..count {
        let len = c.u8()? as usize;
        if len == 0 || len > MAX_ENDPOINT_NAME_LEN {
            return Err(ManifestDecodeError::PeerNameLen);
        }
        let bytes = c.take(len)?;
        if core::str::from_utf8(bytes).is_err() {
            return Err(ManifestDecodeError::PeerNameNotUtf8);
        }
        if peers.iter().any(|p| &p.name[..p.name_len as usize] == bytes) {
            return Err(ManifestDecodeError::DuplicatePeer);
        }
        let mut name = [0u8; MAX_ENDPOINT_NAME_LEN];
        name[..len].copy_from_slice(bytes);
        peers.push(PeerName { name, name_len: len as u8 });
    }
    Ok(peers)
}
