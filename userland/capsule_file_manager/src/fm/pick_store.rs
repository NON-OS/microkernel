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

//! Files' folders as a pick drives them (nonos_pick_wire::Store): reads by
//! window from the file picked, a save appended to its part file, and the
//! part put in its place only when whole. Every call is Files' own, under
//! the owner the window lists its folders as.

extern crate alloc;

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs::{self, VfsStream, VfsWriter};
use nonos_pick_wire::{Store, StoreFailed};

pub struct VfsStore {
    pub owner_pid: u32,
}

impl Store for VfsStore {
    fn read(&mut self, path: &str, offset: u64, max: usize) -> Result<Vec<u8>, StoreFailed> {
        let mut s = VfsStream::open(self.owner_pid, path.as_bytes()).map_err(|_| StoreFailed)?;
        let want = u32::try_from(max).unwrap_or(u32::MAX);
        s.read_window(offset, want).map_err(|_| StoreFailed)
    }

    fn exists(&mut self, path: &str) -> bool {
        matches!(vfs::lookup(self.owner_pid, path.as_bytes()), Ok(Some(_)))
    }

    fn create(&mut self, path: &str) -> Result<(), StoreFailed> {
        VfsWriter::create_new(self.owner_pid, path.as_bytes()).map(drop).map_err(|_| StoreFailed)
    }

    fn append(&mut self, path: &str, data: &[u8]) -> Result<(), StoreFailed> {
        let mut w = VfsWriter::reopen(self.owner_pid, path.as_bytes()).map_err(|_| StoreFailed)?;
        w.append(data).map_err(|_| StoreFailed)
    }

    fn remove(&mut self, path: &str) {
        let _ = vfs::unlink(self.owner_pid, path.as_bytes());
    }

    /// The part takes the name; a file there before it is removed only when
    /// the part cannot take the name while it stands.
    fn finish(&mut self, part: &str, path: &str) -> Result<(), StoreFailed> {
        let (pid, part, path) = (self.owner_pid, part.as_bytes(), path.as_bytes());
        if vfs::rename(pid, part, path).is_ok() {
            return Ok(());
        }
        vfs::unlink(pid, path).map_err(|_| StoreFailed)?;
        vfs::rename(pid, part, path).map_err(|_| StoreFailed)
    }

    /// Kept as the person's Keep in Files keeps it (keep.rs).
    fn keep(&mut self, path: &str) -> Result<(), u8> {
        let mut disk = super::disk::Vfs(self.owner_pid);
        super::keep::keep_asked(&mut disk, nonos_libc::mk_keeping(), path.as_bytes())
    }
}
