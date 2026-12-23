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

// Metadata types the VFS backend hands to std: file size and type (a
// directory, a file, or a link that a stat asked not to follow), the
// readonly permission the store reports, and the three times the store keeps:
// modified, accessed (relatime) and created, which no write moves. Built
// through the pub(crate) constructors so the fields stay private to this file.

use crate::io;
use crate::sys::time::SystemTime;

#[derive(Clone)]
pub struct FileAttr {
    size: u64,
    is_dir: bool,
    // Modified, accessed and created, in unix milliseconds. 0: no time is
    // known, because the store had no clock yet or the reply carried none.
    times: [u64; 3],
    // The store writable flag: the mode owner-write bit, and not under a
    // read-only part of the store.
    writable: bool,
    is_link: bool,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FilePermissions {
    readonly: bool,
}

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct FileType {
    is_dir: bool,
    is_link: bool,
}

impl FileAttr {
    pub(crate) fn new(size: u64, is_dir: bool, times: [u64; 3], writable: bool) -> FileAttr {
        FileAttr { size, is_dir, times, writable, is_link: false }
    }
    // What the store answered for the link itself, never for its target.
    pub(crate) fn link(self) -> FileAttr {
        FileAttr { is_dir: false, is_link: true, ..self }
    }
    pub fn size(&self) -> u64 {
        self.size
    }
    pub fn perm(&self) -> FilePermissions {
        FilePermissions { readonly: !self.writable }
    }
    pub fn file_type(&self) -> FileType {
        FileType { is_dir: self.is_dir, is_link: self.is_link }
    }
    pub fn modified(&self) -> io::Result<SystemTime> {
        known(self.times[0])
    }
    pub fn accessed(&self) -> io::Result<SystemTime> {
        known(self.times[1])
    }
    pub fn created(&self) -> io::Result<SystemTime> {
        known(self.times[2])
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

impl FileType {
    pub(crate) fn new(is_dir: bool) -> FileType {
        FileType { is_dir, is_link: false }
    }
    pub(crate) fn symlink() -> FileType {
        FileType { is_dir: false, is_link: true }
    }
    pub fn is_dir(&self) -> bool {
        self.is_dir
    }
    pub fn is_file(&self) -> bool {
        !self.is_dir && !self.is_link
    }
    pub fn is_symlink(&self) -> bool {
        self.is_link
    }
}

// No time is an error, not 1970: a build tool comparing times would take the
// file for older than everything.
fn known(ms: u64) -> io::Result<SystemTime> {
    if ms == 0 {
        return Err(io::const_error!(
            io::ErrorKind::Other,
            "the file service knows no such time for this file"
        ));
    }
    Ok(SystemTime::from_unix_millis(ms))
}
