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

//! The core's files folder as the box file calls reach it: the store path
//! the guest's own `/root/files` resolves to (file/resolve.rs), so a file
//! the window places is where the core opens it.

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs::{self, VfsStream, VfsWriter};
use nonos_libc::mk_getpid;
use nonos_serve_wire::boxed::FILES_DIR;

use super::boxfile::{Fault, Files};

pub struct GuestFiles {
    pid: u32,
    dir: Vec<u8>,
}

impl GuestFiles {
    pub fn here() -> GuestFiles {
        let dir = crate::linux::file::key(FILES_DIR.as_bytes()).as_bytes().to_vec();
        GuestFiles { pid: mk_getpid(), dir }
    }

    fn path(&self, name: &[u8]) -> Vec<u8> {
        [&self.dir[..], b"/", name].concat()
    }
}

impl Files for GuestFiles {
    fn size(&mut self, name: &[u8]) -> Result<Option<u64>, Fault> {
        match vfs::lookup(self.pid, &self.path(name)) {
            Ok(Some((n, false))) => Ok(Some(n)),
            Ok(Some((_, true))) | Err(_) => Err(Fault),
            Ok(None) => Ok(None),
        }
    }

    fn create(&mut self, name: &[u8]) -> Result<(), Fault> {
        let _ = vfs::mkdir(self.pid, &self.dir);
        VfsWriter::create_new(self.pid, &self.path(name)).map(|_| ()).map_err(|_| Fault)
    }

    fn append(&mut self, name: &[u8], bytes: &[u8]) -> Result<(), Fault> {
        let mut w = VfsWriter::reopen(self.pid, &self.path(name)).map_err(|_| Fault)?;
        w.append(bytes).map_err(|_| Fault)
    }

    fn read(&mut self, name: &[u8], offset: u64, len: usize) -> Result<Vec<u8>, Fault> {
        let mut s = VfsStream::open(self.pid, &self.path(name)).map_err(|_| Fault)?;
        let len = u32::try_from(len).map_err(|_| Fault)?;
        s.read_window(offset, len).map_err(|_| Fault)
    }

    fn remove(&mut self, name: &[u8]) -> Result<(), Fault> {
        vfs::unlink(self.pid, &self.path(name)).map_err(|_| Fault)
    }

    fn used(&mut self) -> Result<u64, Fault> {
        match vfs::lookup(self.pid, &self.dir) {
            Ok(None) => Ok(0),
            Ok(Some((_, true))) => {
                vfs::dirstat(self.pid, &self.dir).map(|(_, _, b, _)| b).map_err(|_| Fault)
            }
            _ => Err(Fault),
        }
    }
}
