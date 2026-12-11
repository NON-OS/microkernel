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

//! Validate the fixed fields of a length-checked package drive header.

use super::Role;
use crate::error::Error;
use crate::layout::{
    CHUNK_BYTES, DOMAIN, DOMAIN_AT, GROUP_CHUNKS, SERIAL_AT, SIGNED_BYTES, VERSION,
};
use crate::le::u32_at;

/// Return the role or the invalid fixed field in a length-checked header.
pub(super) fn check_fields(bytes: &[u8]) -> Result<Role, Error> {
    let role = match u32_at(bytes, 12)? {
        1 => Role::Packages,
        2 => Role::Models,
        value => return Err(Error::Role(value)),
    };
    let version = u32_at(bytes, 8)?;
    if version != VERSION {
        return Err(Error::Version(version));
    }
    let chunk_bytes = u32_at(bytes, 16)?;
    if u64::from(chunk_bytes) != CHUNK_BYTES {
        return Err(Error::ChunkBytes(chunk_bytes));
    }
    let group_chunks = u32_at(bytes, 20)?;
    if u64::from(group_chunks) != GROUP_CHUNKS {
        return Err(Error::GroupChunks(group_chunks));
    }
    if bytes[DOMAIN_AT..DOMAIN_AT + DOMAIN.len()] != DOMAIN {
        return Err(Error::Domain);
    }
    if bytes[SERIAL_AT + 8..SIGNED_BYTES].iter().any(|byte| *byte != 0) {
        return Err(Error::Reserved);
    }
    Ok(role)
}
