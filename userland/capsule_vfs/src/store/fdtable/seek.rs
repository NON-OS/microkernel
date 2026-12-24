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

use super::types::{SeekWhence, Store, StoreError};

impl Store {
    // Move the cursor of an open fd. Any position past end-of-file is allowed,
    // as POSIX and Linux allow it: a position is a number, not storage. A
    // later write zero-fills the gap, and one that would carry the file
    // past the per-file cap is refused there (write.rs); a read there
    // returns nothing. Negative results are invalid.
    pub fn seek(
        &mut self,
        fd: u32,
        owner_pid: u32,
        whence: SeekWhence,
        offset: i64,
    ) -> Result<u64, StoreError> {
        if crate::pkg::is_pkg_fd(fd) {
            return self.pkg.seek(fd, owner_pid, whence, offset);
        }
        if crate::bundles::is_bundle_fd(fd) {
            return self.bundles.seek(fd, owner_pid, whence, offset);
        }
        let (file_idx, pos) = {
            let entry = self.entry(fd, owner_pid)?;
            (entry.file_idx, entry.pos)
        };
        let base: i64 = match whence {
            SeekWhence::Set => 0,
            SeekWhence::Cur => pos as i64,
            SeekWhence::End => self.size_of(file_idx) as i64,
        };
        let target = base.checked_add(offset).ok_or(StoreError::Inval)?;
        if target < 0 {
            return Err(StoreError::Inval);
        }
        let at = self.slot_of(fd).ok_or(StoreError::BadFd)?;
        if let Some(entry) = self.fds[at].as_mut() {
            entry.pos = target as usize;
        }
        Ok(target as u64)
    }
}
