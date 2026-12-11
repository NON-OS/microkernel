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

pub fn stat(p: &Path) -> io::Result<FileAttr> {
    let port = vfs_port()?;
    let rx = call(port, OP_STAT, &path_body(getpid(), p)?, 36)?;
    let b = &rx[BODY_OFF..];
    if b.len() < 12 {
        return Err(err("short stat"));
    }
    let size = u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]);
    let flags = read_u32(b, 8);
    // A time the reply leaves off reads 0, which says no time is known.
    let time =
        |at: usize| b.get(at..at + 8).and_then(|w| w.try_into().ok()).map_or(0, u64::from_le_bytes);
    let times = [time(12), time(20), time(28)];
    // FLAG_DIR is bit 0 and FLAG_WRITABLE bit 1 (capsule_vfs handlers/stat.rs).
    Ok(FileAttr::new(size, flags & 1 != 0, times, flags & 2 != 0))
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
