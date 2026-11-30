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

// Metadata types the VFS backend hands to std: file size and type, the
// readonly permission the store reports, and the modified-time stamp the
// store records. The store keeps no access or creation time, so those answer
// Unsupported rather than a modified time dressed as one. Built through the
// pub(crate) constructors so the fields stay private to this file.

use crate::io;
use crate::sys::time::SystemTime;

#[derive(Clone)]
pub struct FileAttr {
    size: u64,
    is_dir: bool,
    // Last-modified time in unix milliseconds, stamped by the store on
    // create, write and truncate. 0: no time is known, because the store had
    // no clock yet or the reply carried none.
    mtime: u64,
    // The store's writable flag: the mode's owner-write bit, and not under a
    // read-only part of the store.
    writable: bool,
}

#[derive(Copy, Clone, Debug, Default)]
pub struct FileTimes {}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FilePermissions {
    readonly: bool,
}

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct FileType {
    is_dir: bool,
}

impl FileAttr {
    pub(crate) fn new(size: u64, is_dir: bool, mtime: u64, writable: bool) -> FileAttr {
        FileAttr { size, is_dir, mtime, writable }
    }
    pub fn size(&self) -> u64 {
        self.size
    }
    pub fn perm(&self) -> FilePermissions {
        FilePermissions { readonly: !self.writable }
    }
    pub fn file_type(&self) -> FileType {
        FileType { is_dir: self.is_dir }
    }
    pub fn modified(&self) -> io::Result<SystemTime> {
        // No time is an error, not 1970: a build tool comparing times would
        // take the file for older than everything.
        if self.mtime == 0 {
            return Err(io::const_error!(io::ErrorKind::Other, "the file service knows no modified time for this file"));
        }
        Ok(SystemTime::from_unix_millis(self.mtime))
    }
    pub fn accessed(&self) -> io::Result<SystemTime> {
        Err(io::const_error!(io::ErrorKind::Unsupported, "the file service keeps no access time"))
    }
    pub fn created(&self) -> io::Result<SystemTime> {
        // The stamp moves on every write, so it is no creation time.
        Err(io::const_error!(io::ErrorKind::Unsupported, "the file service keeps no creation time"))
    }
}

impl FilePermissions {
    pub fn readonly(&self) -> bool {
        self.readonly
    }
    pub fn set_readonly(&mut self, readonly: bool) {
        self.readonly = readonly;
    }
}

impl FileTimes {
    pub fn set_accessed(&mut self, _t: SystemTime) {}
    pub fn set_modified(&mut self, _t: SystemTime) {}
}

impl FileType {
    pub(crate) fn new(is_dir: bool) -> FileType {
        FileType { is_dir }
    }
    pub fn is_dir(&self) -> bool {
        self.is_dir
    }
    pub fn is_file(&self) -> bool {
        !self.is_dir
    }
    pub fn is_symlink(&self) -> bool {
        false
    }
}
