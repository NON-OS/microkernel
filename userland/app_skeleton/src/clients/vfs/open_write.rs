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

//! The open behind write_file and VfsWriter: a handle for writing, the file
//! made when it is not there. The store, as open(2), makes no file under a
//! directory that is not there, and the apps that write through these name
//! files in directories a fresh machine may not have yet (settings, records,
//! downloads). So a create refused for a missing parent makes the parent,
//! by name (mkdir -p), and is asked once more.

use alloc::vec::Vec;

use crate::wire::{read_u32, HDR_LEN};

/// ENOENT, as the store answers a create under a missing directory.
const NOT_FOUND: i32 = -2;

/// Open `path` with `flags` and O_WRITE: the handle or the refusal of the store
/// (its status), inside a request that could not be made at all.
pub(super) fn open_write(
    port: u32,
    owner_pid: u32,
    path: &[u8],
    flags: u32,
    rx: &mut [u8],
) -> Result<Result<u32, i32>, &'static str> {
    if path.is_empty() || path.len() > 255 {
        return Err("vfs path invalid");
    }
    let flags = flags | super::types::O_WRITE;
    let mut open = Vec::with_capacity(9 + path.len());
    open.extend_from_slice(&owner_pid.to_le_bytes());
    open.push(path.len() as u8);
    open.extend_from_slice(path);
    open.extend_from_slice(&flags.to_le_bytes());
    let (mut status, mut total) = super::call::call(port, super::types::OP_OPEN, 5, &open, rx)?;
    let parent = path.iter().rposition(|b| *b == b'/').filter(|at| *at > 0);
    if let (NOT_FOUND, true, Some(at)) = (status, flags & super::types::O_CREATE != 0, parent) {
        // A parent that cannot be made leaves the second open refused as
        // the first was, which is the answer the caller gets.
        let _ = super::mkdir::mkdir(owner_pid, &path[..at]);
        (status, total) = super::call::call(port, super::types::OP_OPEN, 5, &open, rx)?;
    }
    if status != 0 || total < HDR_LEN + 8 {
        return Ok(Err(status));
    }
    read_u32(rx, HDR_LEN + 4).map(Ok)
}
