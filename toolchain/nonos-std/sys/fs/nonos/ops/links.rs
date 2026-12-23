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

// Symbolic links through the vfs (capsule_vfs store/fdtable/links.rs): a link
// stands only strictly below /tmp and outside the tool trees, and only the
// process that made it follows, reads or moves it. The store keeps no hard
// links, so `link` stays unsupported rather than copying or failing late.

use crate::io;
use crate::path::{Path, PathBuf};
use crate::sys::fs::nonos::transport::{
    call, getpid, path_body, vfs_port, BODY_OFF, OP_READLINK, OP_SYMLINK,
};
use crate::sys::unsupported;

// The longest target the store keeps, the longest path a request names.
const TARGET_MAX: usize = 255;

/// The target text exactly as `symlink` was given it; a refusal is the
/// errno of the store (EINVAL for a file or directory, EACCES for a link
/// another process made).
pub fn readlink(p: &Path) -> io::Result<PathBuf> {
    // One extra byte keeps an oversized reply distinguishable after IPC clipping.
    let rx = call(vfs_port()?, OP_READLINK, &path_body(getpid(), p)?, TARGET_MAX + 1)?;
    let target = rx.get(BODY_OFF..).filter(|t| !t.is_empty() && t.len() <= TARGET_MAX);
    let text = target.and_then(|t| crate::str::from_utf8(t).ok());
    let Some(text) = text else {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid VFS readlink reply"));
    };
    Ok(PathBuf::from(text))
}

/// The target goes as written, never joined to the working directory: a
/// relative target is read from the directory of the link when followed.
pub fn symlink(original: &Path, link: &Path) -> io::Result<()> {
    let target = original.as_os_str().as_encoded_bytes();
    let Ok(len) = u8::try_from(target.len()) else {
        return Err(io::Error::new(io::ErrorKind::InvalidFilename, "link target too long"));
    };
    let mut body = path_body(getpid(), link)?;
    body.push(len);
    body.extend_from_slice(target);
    call(vfs_port()?, OP_SYMLINK, &body, 0).map(drop)
}

pub fn link(_src: &Path, _dst: &Path) -> io::Result<()> {
    unsupported()
}
