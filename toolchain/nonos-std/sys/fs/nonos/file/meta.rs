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
// size stat the path captured at open, and set_permissions sets it there;
// duplicate is unsupported (the protocol has no dup). set_times sets the
// the times of the path, as set_permissions does its mode.

use super::File;
use crate::io;
use crate::path::Path;
use crate::sys::fs::nonos::attr::{FileAttr, FilePermissions};
use crate::sys::fs::nonos::times::FileTimes;
use crate::sys::fs::nonos::ops::stat;
use crate::sys::fs::nonos::transport::err;
use crate::sys::unsupported;

impl File {
    pub fn file_attr(&self) -> io::Result<FileAttr> {
        stat(self.path()?)
    }

    pub fn size(&self) -> Option<io::Result<u64>> {
        Some(self.file_attr().map(|a| a.size()))
    }

    pub fn duplicate(&self) -> io::Result<File> {
        unsupported()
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
