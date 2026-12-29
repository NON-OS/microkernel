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

//! Rename or move an entry: the body is the pid of the caller, then the
//! length-prefixed old and new absolute paths. Moving a file into a folder
//! is just a rename to a path under that folder.

use alloc::vec;
use alloc::vec::Vec;

use nonos_libc::mk_getpid;

use super::call::call_status;
use super::constants::OP_RENAME;
use super::path;

const EINVAL: i32 = -22;

/// Ok, or why not: the server errno, or `EINVAL` for a path it will not send.
pub fn rename(old: &[u8], new: &[u8]) -> Result<(), i32> {
    send(old, new, false)
}

/// `rename` that takes the place of a file at `new` in the same step, as
/// rename(2) does: a reader finds the old file or the new one, never neither.
pub fn replace(old: &[u8], new: &[u8]) -> Result<(), i32> {
    send(old, new, true)
}

fn send(old: &[u8], new: &[u8], replace: bool) -> Result<(), i32> {
    if !path::is_valid(old) || !path::is_valid(new) {
        return Err(EINVAL);
    }
    let pid = mk_getpid();
    let mut body = Vec::with_capacity(6 + old.len() + new.len());
    body.extend_from_slice(&pid.to_le_bytes());
    body.push(old.len() as u8);
    body.extend_from_slice(old);
    body.push(new.len() as u8);
    body.extend_from_slice(new);
    if replace {
        body.push(1);
    }
    let mut rx = vec![0u8; 64];
    call_status(OP_RENAME, &body, &mut rx).map(|_| ())
}
