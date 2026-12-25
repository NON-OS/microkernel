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

use alloc::vec;

use crate::wire::{read_u32, read_u64, HDR_LEN};

// Store occupancy: (file_count, bytes_used, max_files). Lets a caller show how
// full the filesystem is.
pub fn usage(owner_pid: u32) -> Result<(u32, u64, u32), &'static str> {
    let port = super::resolve::vfs_port();
    let body = owner_pid.to_le_bytes();
    let mut rx = vec![0u8; HDR_LEN + 20];
    let (status, total) = super::call::call(port, super::types::OP_USAGE, 14, &body, &mut rx)?;
    if status != 0 || total < HDR_LEN + 20 {
        return Err("vfs usage failed");
    }
    let files = read_u32(&rx, HDR_LEN + 4)?;
    let bytes = read_u64(&rx, HDR_LEN + 8)?;
    let max = read_u32(&rx, HDR_LEN + 16)?;
    Ok((files, bytes, max))
}

/// Files, bytes in use and the file-slot ceiling, as `usage` gives them.
pub type Usage = (u32, u64, u32);
/// The byte budget and what of it is free.
pub type Space = (u64, u64);

/// The store's occupancy as `usage` gives it, and its byte budget with what
/// of it is free, which the vfs sends after them; None for that pair from a
/// vfs that sends only the first three. Free reaching 0 is the store full.
pub fn usage_space(owner_pid: u32) -> Result<(Usage, Option<Space>), &'static str> {
    let port = super::resolve::vfs_port();
    let body = owner_pid.to_le_bytes();
    let mut rx = vec![0u8; HDR_LEN + 36];
    let (status, total) = super::call::call(port, super::types::OP_USAGE, 14, &body, &mut rx)?;
    if status != 0 || total < HDR_LEN + 20 {
        return Err("vfs usage failed");
    }
    let files = read_u32(&rx, HDR_LEN + 4)?;
    let bytes = read_u64(&rx, HDR_LEN + 8)?;
    let max = read_u32(&rx, HDR_LEN + 16)?;
    let space = if total >= HDR_LEN + 36 {
        Some((read_u64(&rx, HDR_LEN + 20)?, read_u64(&rx, HDR_LEN + 28)?))
    } else {
        None
    };
    Ok(((files, bytes, max), space))
}
