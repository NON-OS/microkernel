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

use alloc::vec::Vec;

use super::types::{Store, StoreError};
use crate::blk::streamed::{read_range, Extent};

impl Store {
    /// Up to `max` bytes from the position of `fd`, which moves past them.
    /// A file of this store answers fewer only at its end; a /pkg or bundle
    /// handle is read by its own store.
    ///
    /// # Errors
    /// A handle `owner_pid` does not hold, or a device that fails a read of a
    /// streamed entry.
    pub fn read(&mut self, fd: u32, owner_pid: u32, max: usize) -> Result<Vec<u8>, StoreError> {
        if crate::pkg::is_pkg_fd(fd) {
            return self.pkg.read(fd, owner_pid, max);
        }
        if crate::bundles::is_bundle_fd(fd) {
            return self.bundles.read(fd, owner_pid, max);
        }
        let (file_idx, pos) = {
            let entry = self.entry(fd, owner_pid)?;
            (entry.file_idx, entry.pos)
        };
        if let Some(extent) = self.files[file_idx].streamed {
            let out = streamed_read(&extent, pos, max)?;
            let at = self.slot_of(fd).ok_or(StoreError::BadFd)?;
            if let Some(entry) = self.fds[at].as_mut() {
                entry.pos = pos + out.len();
            }
            self.note_read(file_idx);
            return Ok(out);
        }
        let data = &self.files[file_idx].data;
        // SEEK may leave the position past the end (a write there fills the
        // gap); a read from there is at end of file and moves nothing.
        let from = pos.min(data.len());
        let n = max.min(data.len() - from);
        let out = data[from..from + n].to_vec();
        let at = self.slot_of(fd).ok_or(StoreError::BadFd)?;
        if let Some(entry) = self.fds[at].as_mut() {
            entry.pos = pos + n;
        }
        self.note_read(file_idx);
        Ok(out)
    }
}

/// Up to `max` bytes of a streamed entry from `pos`, served from the device
/// a request at a time until `max` or the end. One device request is under
/// half what a reader may ask, and a reader takes a short read for the end
/// of the file (`app_skeleton/src/clients/vfs/read_file.rs`), so a read cut
/// at one request handed a reader the first device request of a streamed
/// file as all of it. A device that fails a request fails the read with
/// EIO, as any failed device read answers, and nothing is kept.
fn streamed_read(extent: &Extent, pos: usize, max: usize) -> Result<Vec<u8>, StoreError> {
    let mut out = Vec::new();
    while out.len() < max {
        let at = u64::try_from(pos.saturating_add(out.len())).map_err(|_| StoreError::Inval)?;
        let more = read_range(extent, at, max - out.len()).map_err(|_| StoreError::Io)?;
        if more.is_empty() {
            break;
        }
        out.extend_from_slice(&more);
    }
    Ok(out)
}
