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

//! File service metadata and existence queries over `OP_STAT`: following a
//! link at the last component, or with `REQ_NOFOLLOW`, describing the link.
//! A refusal at a folder that holds the file root is that folder
//! (`root_dir.rs`).

use super::root_dir;
use crate::io;
use crate::path::Path;
use crate::sys::fs::nonos::attr::FileAttr;
use crate::sys::fs::nonos::transport::{
    call_flagged, err, file_root, getpid, path_body, read_u32, vfs_port, BODY_OFF, OP_STAT,
    REQ_NOFOLLOW,
};
use crate::sys::pal::cwd::absolute;

// OP_STAT returns size, flags, three times, inode number and permission bits.
const STAT_BODY_BYTES: usize = 48;

/// Read current metadata, refusing an incomplete or oversized file service reply.
pub fn stat(p: &Path) -> io::Result<FileAttr> {
    held(p, 0)
}

pub fn lstat(p: &Path) -> io::Result<FileAttr> {
    held(p, REQ_NOFOLLOW)
}

fn held(p: &Path, req_flags: u16) -> io::Result<FileAttr> {
    let folder = || FileAttr::new(0, true, [0; 3], false);
    root_dir::found(&absolute(p), query(p, req_flags), file_root, folder)
}

fn query(p: &Path, req_flags: u16) -> io::Result<FileAttr> {
    let port = vfs_port()?;
    // One extra byte keeps an oversized reply distinguishable after IPC clipping.
    let rx = call_flagged(port, OP_STAT, req_flags, &path_body(getpid(), p)?, STAT_BODY_BYTES + 1)?;
    let body = rx.get(BODY_OFF..).and_then(|b| <&[u8; STAT_BODY_BYTES]>::try_from(b).ok());
    let Some(body) = body else {
        return Err(err("invalid VFS stat reply size"));
    };
    let word = |at| u64::from_le_bytes(core::array::from_fn(|i| body[at + i]));
    let flags = read_u32(body, 8);
    let times = [word(12), word(20), word(28)];
    // FLAG_DIR is bit 0, FLAG_WRITABLE bit 1 and FLAG_LINK bit 2.
    let attr = FileAttr::new(word(0), flags & 1 != 0, times, flags & 2 != 0);
    Ok(if flags & 4 != 0 { attr.link() } else { attr })
}

/// Return false for a missing path and preserve other metadata errors.
pub fn exists(p: &Path) -> io::Result<bool> {
    match stat(p) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}
