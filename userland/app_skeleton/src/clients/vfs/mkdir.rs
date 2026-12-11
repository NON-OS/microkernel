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

use alloc::{vec, vec::Vec};

use crate::wire::HDR_LEN;

/// Make `path` and any directory missing above it, as mkdir -p. The store
/// is asked for that by name (MKDIR_PARENTS): its own mkdir, as mkdir(2),
/// needs the parent there. A directory already there is no error.
pub fn mkdir(owner_pid: u32, path: &[u8]) -> Result<(), &'static str> {
    send(owner_pid, path, &[super::types::MKDIR_PARENTS])
}

/// Make `path` alone, as mkdir(2): an error when its parent is not a
/// directory or when `path` is already there.
pub fn mkdir_one(owner_pid: u32, path: &[u8]) -> Result<(), &'static str> {
    send(owner_pid, path, &[])
}

fn send(owner_pid: u32, path: &[u8], flags: &[u8]) -> Result<(), &'static str> {
    if path.is_empty() || path.len() > 255 {
        return Err("vfs path invalid");
    }
    let port = super::resolve::vfs_port();
    let mut body = Vec::with_capacity(6 + path.len());
    body.extend_from_slice(&owner_pid.to_le_bytes());
    body.push(path.len() as u8);
    body.extend_from_slice(path);
    body.extend_from_slice(flags);
    let mut rx = vec![0u8; HDR_LEN + 8];
    let (status, _) = super::call::call(port, super::types::OP_MKDIR, 8, &body, &mut rx)?;
    if status != 0 {
        return Err(super::errmsg::errmsg(status));
    }
    Ok(())
}
