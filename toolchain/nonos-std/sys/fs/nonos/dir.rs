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
// the directory's own entries from the length-prefixed name list,
// DirBuilder issues OP_MKDIR. The store marks a directory by a trailing
// slash on its listed name.

use super::attr::{FileAttr, FileType};
use super::transport::{call, getpid, path_body, vfs_port, BODY_OFF, OP_LIST, OP_MKDIR};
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
        Ok(FileType::new(self.is_dir))
    }
}

impl DirBuilder {
    pub fn new() -> DirBuilder {
        DirBuilder {}
    }
    pub fn mkdir(&self, p: &Path) -> io::Result<()> {
        let port = vfs_port()?;
        call(port, OP_MKDIR, &path_body(getpid(), p)?, 0).map(|_| ())
    }
}

pub fn readdir(p: &Path) -> io::Result<ReadDir> {
    let port = vfs_port()?;
    let rx = call(port, OP_LIST, &path_body(getpid(), p)?, 65536)?;
    // OP_LIST answers every stored name that begins with the path, whole and
    // at every depth: the directory itself, everything beneath it, and a
    // sibling that only shares the prefix ("/tmp/a" for "/tmp/ab"). A
    // directory's entries are the first component under "<dir>/", once each,
    // as capsule_linux reads the same listing (file/dir_children.rs). Taken
    // as they came, a listing held the directory itself, so remove_dir_all
    // recursed into its own path until the stack ran out.
    let dir = crate::sys::pal::cwd::absolute(p).into_os_string().into_encoded_bytes();
    let at: &[u8] = if dir == b"/" { b"" } else { &dir };
    let mut out: Vec<DirEntry> = Vec::new();
    let mut body = &rx[BODY_OFF..];
    while !body.is_empty() {
        let len = body[0] as usize;
        if body.len() < 1 + len {
            break;
        }
        let key = &body[1..1 + len];
        body = &body[1 + len..];
        if key.len() <= at.len() + 1 || !key.starts_with(at) || key[at.len()] != b'/' {
            continue;
        }
        let rest = &key[at.len() + 1..];
        let end = rest.iter().position(|b| *b == b'/').unwrap_or(rest.len());
        let Ok(name) = crate::str::from_utf8(&rest[..end]) else {
            continue;
        };
        // Never an entry, as the C library's readdir agrees: no name, the
        // directory itself or its parent, or a name holding NUL.
        if name.is_empty() || name == "." || name == ".." || name.contains('\0') {
            continue;
        }
        // A directory is listed with a trailing '/', or shows by what is
        // stored beneath it.
        let is_dir = end < rest.len();
        match out.iter_mut().find(|e| e.name.as_os_str() == name) {
            Some(seen) => seen.is_dir |= is_dir,
            None => out.push(DirEntry { dir: p.to_path_buf(), name: PathBuf::from(name), is_dir }),
        }
    }
    Ok(ReadDir { entries: out.into_iter() })
}
