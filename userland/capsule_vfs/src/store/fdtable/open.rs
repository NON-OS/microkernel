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

use super::lock::Lock;
use super::types::{
    File, OpenFd, Store, StoreError, StoreResult, MAX_FILES, MODE_WRITE, PER_OWNER_FDS,
};

impl Store {
    // The OPEN request fields one for one, as handlers/open.rs reads them
    // and the tests of the store name them.
    #[allow(clippy::too_many_arguments)]
    pub fn open(
        &mut self,
        path: &str,
        owner_pid: u32,
        create: bool,
        exclusive: bool,
        truncate: bool,
        append: bool,
        writable: bool,
    ) -> Result<u32, StoreError> {
        if let Some(rel) = crate::pkg::rel(path) {
            return self.pkg.open(rel, owner_pid);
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
            Some(i) => i,
            None => self.create_file(path, create, owner_pid)?,
        };
        if self.files[file_idx].is_dir {
            return Err(StoreError::IsDir);
        }
        /*
         * The handle is writable only if the caller was allowed to write, the
         * the permissions of the file permit it, and no other process holds it as
         * a pack (held.rs). Truncating a read-only file is refused.
         */
        let mode_writable = self.files[file_idx].mode & MODE_WRITE != 0;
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
        self.fds[fd_slot] = Some(OpenFd { file_idx, owner_pid, pos: 0, append, writable, lock });
        Ok(fd_slot as u32)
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
        self.open(path, owner_pid, true, false, false, append, writable)
    }

    fn create_file(&mut self, path: &str, create: bool, owner: u32) -> StoreResult<usize> {
        if !create {
            return Err(StoreError::NotFound);
        }
        if self.files.len() >= MAX_FILES || !self.may_name(owner, 1) {
            return Err(StoreError::Full);
        }
        self.files.push(File::new(String::from(path), Vec::new(), false, owner));
        Ok(self.files.len() - 1)
    }
}
