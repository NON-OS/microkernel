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

//! File service metadata and existence queries over OP_STAT.

use crate::io;
use crate::path::Path;
use crate::sys::fs::nonos::attr::FileAttr;
use crate::sys::fs::nonos::transport::{
    call, err, getpid, path_body, read_u32, vfs_port, BODY_OFF, OP_STAT,
};

// OP_STAT returns size, flags, three times, inode number and permission bits.
const STAT_BODY_BYTES: usize = 48;

/// Read current metadata, refusing an incomplete or oversized file service reply.
pub fn stat(p: &Path) -> io::Result<FileAttr> {
    let port = vfs_port()?;
    // One extra byte keeps an oversized reply distinguishable after IPC clipping.
    let rx = call(port, OP_STAT, &path_body(getpid(), p)?, STAT_BODY_BYTES + 1)?;
    let body = rx.get(BODY_OFF..).and_then(|b| <&[u8; STAT_BODY_BYTES]>::try_from(b).ok());
    let Some(body) = body else {
        return Err(err("invalid VFS stat reply size"));
    };
    let word = |at| u64::from_le_bytes(core::array::from_fn(|i| body[at + i]));
    let flags = read_u32(body, 8);
    let times = [word(12), word(20), word(28)];
    // FLAG_DIR is bit 0 and FLAG_WRITABLE bit 1.
    Ok(FileAttr::new(word(0), flags & 1 != 0, times, flags & 2 != 0))
}

pub fn lstat(p: &Path) -> io::Result<FileAttr> {
    stat(p)
}

/// Return false for a missing path and preserve other metadata errors.
pub fn exists(p: &Path) -> io::Result<bool> {
    match stat(p) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}
