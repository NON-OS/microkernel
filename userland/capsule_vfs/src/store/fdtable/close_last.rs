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

//! The handle an open made that never reached its caller: the caller gave
//! up waiting, the kernel dropped the late answer, and the handle stayed
//! open, one per late open, until the caller ended. A caller that runs a
//! long time, such as policy asking for its records while vfs loads, ran
//! out of handles that way. Its next request closes the handle its last
//! open made, which vfs, serving one request at a time in order, has made
//! by then.

use super::types::Store;

impl Store {
    /// Close the handle `owner_pid`'s last open made, if it is still where
    /// it began (no read, write or seek moved it): true when one was closed.
    /// A handle an earlier open made and the caller has read is never it.
    pub fn close_last(&mut self, owner_pid: u32) -> bool {
        let last = (0..self.fds.len())
            .filter(|&i| self.fds[i].as_ref().is_some_and(|fd| fd.owner_pid == owner_pid))
            .max_by_key(|&i| self.fds[i].as_ref().map_or(0, |fd| fd.opened));
        let Some(i) = last.filter(|&i| self.fds[i].as_ref().is_some_and(|fd| fd.pos == 0)) else {
            return false;
        };
        let was = self.fds[i].take();
        if let Some(file) = was.filter(|e| e.writable).and_then(|e| self.files.get_mut(e.file_idx))
        {
            super::budget::trim(&mut file.data);
        }
        true
    }
}
