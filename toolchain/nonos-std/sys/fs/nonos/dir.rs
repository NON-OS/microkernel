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

// Directory reads and creation over the VFS: readdir issues OP_LIST and keeps
// the entries of the directory (listing.rs), DirBuilder issues OP_MKDIR, a
// refusal at a folder that holds the file root read as EEXIST (root_dir.rs).

use super::attr::{FileAttr, FileType};
use super::listing::{self, Kind};
use super::ops::root_dir;
use super::transport::{call, file_root, getpid, path_body, vfs_port, BODY_OFF, OP_LIST, OP_MKDIR};
use crate::ffi::OsString;
use crate::fmt;
use crate::io;
use crate::path::{Path, PathBuf};
use crate::vec::Vec;

pub struct ReadDir {
    entries: crate::vec::IntoIter<DirEntry>,
}

#[derive(Clone)]
pub struct DirEntry {
    // The directory read, as the caller named it, so path() is that joined
    // with the entry's name, as std promises.
    pub(super) dir: PathBuf,
    pub(super) name: PathBuf,
    pub(super) is_dir: bool,
    // Only for a link this process made: of another it is a name, as this
    // process may not follow it.
    pub(super) is_link: bool,
}

#[derive(Debug)]
pub struct DirBuilder {}

impl fmt::Debug for ReadDir {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReadDir").finish_non_exhaustive()
    }
}

impl Iterator for ReadDir {
    type Item = io::Result<DirEntry>;
    fn next(&mut self) -> Option<io::Result<DirEntry>> {
        self.entries.next().map(Ok)
    }
}

impl DirEntry {
    pub fn path(&self) -> PathBuf {
        self.dir.join(&self.name)
    }
    pub fn file_name(&self) -> OsString {
        self.name.as_os_str().to_os_string()
    }
    pub fn metadata(&self) -> io::Result<FileAttr> {
        super::ops::lstat(&self.path())
    }
    pub fn file_type(&self) -> io::Result<FileType> {
        Ok(if self.is_link { FileType::symlink() } else { FileType::new(self.is_dir) })
    }
}

impl DirBuilder {
    pub fn new() -> DirBuilder {
        DirBuilder {}
    }
    pub fn mkdir(&self, p: &Path) -> io::Result<()> {
        let port = vfs_port()?;
        let asked = call(port, OP_MKDIR, &path_body(getpid(), p)?, 0).map(|_| ());
        root_dir::made(&crate::sys::pal::cwd::absolute(p), asked, file_root)
    }
}

pub fn readdir(p: &Path) -> io::Result<ReadDir> {
    let port = vfs_port()?;
    let rx = call(port, OP_LIST, &listing::body(getpid(), p)?, 65536)?;
    let dir = crate::sys::pal::cwd::absolute(p).into_os_string().into_encoded_bytes();
    let at: &[u8] = if dir == b"/" { b"" } else { &dir };
    let entry = |(name, kind): (&str, Kind)| DirEntry {
        dir: p.to_path_buf(),
        name: PathBuf::from(name),
        is_dir: kind == Kind::Dir,
        is_link: kind == Kind::Link,
    };
    let out: Vec<DirEntry> = listing::children(rx.get(BODY_OFF..).unwrap_or_default(), at)
        .into_iter()
        .map(entry)
        .collect();
    Ok(ReadDir { entries: out.into_iter() })
}
