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

use alloc::string::String;
use alloc::vec::Vec;

use super::budget_size::names;
use super::lock::Lock;
use super::open_mode::OpenMode;
use super::types::{File, OpenFd, Store, StoreError, StoreResult, MODE_WRITE, PER_OWNER_FDS};

impl Store {
    pub fn open(&mut self, path: &str, owner_pid: u32, mode: OpenMode) -> Result<u32, StoreError> {
        let OpenMode { create, exclusive, truncate, append, writable, demand } = mode;
        if let Some(rel) = crate::pkg::rel(path) {
            return self.pkg.open(rel, owner_pid);
        }
        if crate::store::toolchains::under(path) {
            let writes = create || exclusive || truncate || append || writable || demand;
            return self.bundles.open(path, owner_pid, writes);
        }
        // Refused before anything is created or truncated, so an owner at its
        // share changes nothing by asking.
        if self.held_by(owner_pid) >= PER_OWNER_FDS {
            return Err(StoreError::Full);
        }
        // Exclusive: the name must be free, checked and created in this one
        // request, so no other client open falls between the two.
        // A free handle is found before a file is created, so a full table
        // refuses without leaving a new empty file behind.
        let fd_slot = self.fds.iter().position(|s| s.is_none()).ok_or(StoreError::Full)?;
        let file_idx = match self.find(path) {
            Some(_) if exclusive => return Err(StoreError::Exists),
            None if self.link_at(path).is_some() => return Err(StoreError::Exists),
            Some(i) => i,
            None => self.create_file(path, create, owner_pid)?,
        };
        if self.files[file_idx].is_dir {
            return Err(StoreError::IsDir);
        }
        /*
         * The handle is writable only if the caller was allowed to write, the
         * the permissions of the file permit it, and no other process holds it as
         * a pack (held.rs). Truncating a read-only file is refused, and so
         * is an open that demands a write (O_WRITE) of one, as open(2)
         * refuses O_WRONLY on a file without its write bit.
         */
        let mode_writable = self.files[file_idx].mode & MODE_WRITE != 0;
        if demand && !mode_writable {
            return Err(StoreError::AccessDenied);
        }
        let writable = writable && mode_writable && !self.held_by_another(path, owner_pid);
        if truncate {
            if !writable {
                return Err(StoreError::AccessDenied);
            }
            super::zeroize::zeroize(&mut self.files[file_idx].data);
            self.files[file_idx].data.clear();
        }
        // Every handle starts at the beginning, append ones too, as O_APPEND does: an append
        // the writes of handle go to the end whatever its position (write.rs), and its reads start
        // at the top, so a file opened to read and append is read whole first.
        let lock = Lock::Unlocked;
        self.opens += 1;
        let opened = self.opens;
        let fd = OpenFd { file_idx, owner_pid, pos: 0, append, writable, lock, opened };
        self.fds[fd_slot] = Some(fd);
        Ok(self.next_fd(fd_slot))
    }

    /// Create `path` and open it, or refuse with `Exists` if it is there: O_EXCL. The store
    /// serves one request at a time, so no other client can create the file between the check
    /// and the create, and of two callers asking for the same new file exactly one gets it. That
    /// is what a lock file relies on.
    pub fn open_new(
        &mut self,
        path: &str,
        owner_pid: u32,
        append: bool,
        writable: bool,
    ) -> Result<u32, StoreError> {
        if self.find(path).is_some() {
            return Err(StoreError::Exists);
        }
        self.open(path, owner_pid, OpenMode::new(true, false, false, append, writable))
    }

    fn create_file(&mut self, path: &str, create: bool, owner: u32) -> StoreResult<usize> {
        if !create {
            return Err(StoreError::NotFound);
        }
        // As open(2): no file is made in a directory that is not there.
        self.parent_ready(path)?;
        if self.files.len() >= names() || !self.may_name(owner, 1) {
            return Err(StoreError::Full);
        }
        self.add(File::new(String::from(path), Vec::new(), false, owner));
        Ok(self.files.len() - 1)
    }
}
