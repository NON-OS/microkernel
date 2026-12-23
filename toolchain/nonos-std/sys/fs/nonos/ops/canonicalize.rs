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

// Canonicalize a path: the absolute path with every link on its way
// replaced by its target, as realpath in the C library gives it
// (canon_walk.rs). Every component below the file root is known to exist,
// by its readlink or by a stat that does not follow, and none at or above
// the root, which a rooted caller may not stat, is asked.

use super::canon_walk::walk;
use super::links::readlink;
use crate::io;
use crate::path::{Path, PathBuf};
use crate::sys::fs::nonos::ops::lstat;
use crate::sys::fs::nonos::transport::{cwd_bytes, file_root};

pub fn canonicalize(p: &Path) -> io::Result<PathBuf> {
    // realpath answers ENOENT for an empty path, not the working directory.
    if p.as_os_str().is_empty() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "empty path"));
    }
    let abs: PathBuf = if p.is_absolute() {
        p.to_path_buf()
    } else {
        let cwd = cwd_bytes();
        let base = match crate::str::from_utf8(&cwd) {
            Ok(s) if !s.is_empty() => PathBuf::from(s),
            _ => PathBuf::from("/"),
        };
        base.join(p)
    };
    walk(&abs, file_root().as_deref(), readlink, |p| Ok(lstat(p)?.file_type().is_symlink()))
}
