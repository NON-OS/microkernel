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

// Metadata and the operations that have no VFS by-fd form. file_attr and
// size stat the path captured at open, and set_permissions and set_times set
// it there. duplicate is dup(2): a second descriptor over the same vfs
// handle, so the two share an offset and a lock as an open file description
// does, and the handle closes when the last of them drops.

use super::File;
use crate::io;
use crate::os::fd::{AsRawFd, FromRawFd};
use crate::path::Path;
use crate::sys::fd::{FileDesc, dup_fd};
use crate::sys::fs::nonos::attr::{FileAttr, FilePermissions};
use crate::sys::fs::nonos::ops::stat;
use crate::sys::fs::nonos::times::FileTimes;
use crate::sys::fs::nonos::transport::err;

impl File {
    pub fn file_attr(&self) -> io::Result<FileAttr> {
        stat(self.path()?)
    }

    pub fn size(&self) -> Option<io::Result<u64>> {
        Some(self.file_attr().map(|a| a.size()))
    }

    pub fn duplicate(&self) -> io::Result<File> {
        let raw = dup_fd(self.desc.as_raw_fd())?;
        // SAFETY: dup_fd has just installed `raw` in the descriptor table, so
        // it is open, and nothing else holds it, so this is its one owner.
        let desc = unsafe { FileDesc::from_raw_fd(raw) };
        Ok(File { port: self.port, fd: self.fd, path: self.path.clone(), desc })
    }

    pub fn set_permissions(&self, perm: FilePermissions) -> io::Result<()> {
        crate::sys::fs::nonos::ops::set_perm(self.path()?, perm)
    }

    pub fn set_times(&self, times: FileTimes) -> io::Result<()> {
        crate::sys::fs::nonos::ops::set_times(self.path()?, times)
    }

    fn path(&self) -> io::Result<&Path> {
        Ok(Path::new(crate::str::from_utf8(&self.path).map_err(|_| err("bad path"))?))
    }
}
