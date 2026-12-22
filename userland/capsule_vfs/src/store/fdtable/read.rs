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

impl Store {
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
            // Served from the device, the worth of a request at a time; a device
            // that fails the read fails this one, and nothing is kept.
            let out = crate::blk::streamed::read_range(&extent, pos as u64, max)
                .map_err(|_| StoreError::Inval)?;
            if let Some(entry) = self.fds[fd as usize].as_mut() {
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
        if let Some(entry) = self.fds[fd as usize].as_mut() {
            entry.pos = pos + n;
        }
        self.note_read(file_idx);
        Ok(out)
    }
}
