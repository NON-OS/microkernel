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

//! Reads and writes at a named offset that leave the handle position as it
//! was: pread(2) and pwrite(2). A client that seeks, transfers and seeks back
//! races every other thread using the same handle between its three
//! requests; the store serves one request at a time, so the same three steps
//! made here are one step to every client.

use alloc::vec::Vec;

use super::types::{SeekWhence, Store, StoreError};

impl Store {
    /// Up to `max` bytes from `at`. A handle under /pkg is served the same
    /// way, through its own seek and read.
    pub fn read_at(
        &mut self,
        fd: u32,
        owner_pid: u32,
        at: u64,
        max: usize,
    ) -> Result<Vec<u8>, StoreError> {
        let was = self.moved_to(fd, owner_pid, at)?;
        let out = self.read(fd, owner_pid, max);
        self.seek(fd, owner_pid, SeekWhence::Set, was)?;
        out
    }

    /// `bytes` written at `at`, zero-filling any gap past the end as a write
    /// after a seek does. An append handle writes at the end, as the Linux
    /// pwrite does on an O_APPEND file.
    pub fn write_at(
        &mut self,
        fd: u32,
        owner_pid: u32,
        at: u64,
        bytes: &[u8],
    ) -> Result<u32, StoreError> {
        let was = self.moved_to(fd, owner_pid, at)?;
        let out = self.write(fd, owner_pid, bytes);
        self.seek(fd, owner_pid, SeekWhence::Set, was)?;
        out
    }

    /// Put the handle at `at` and answer where it was, as an offset a seek
    /// takes back. An offset past i64 is refused before anything moves.
    fn moved_to(&mut self, fd: u32, owner_pid: u32, at: u64) -> Result<i64, StoreError> {
        let at = i64::try_from(at).map_err(|_| StoreError::Inval)?;
        let was = self.seek(fd, owner_pid, SeekWhence::Cur, 0)?;
        let was = i64::try_from(was).map_err(|_| StoreError::Inval)?;
        self.seek(fd, owner_pid, SeekWhence::Set, at)?;
        Ok(was)
    }
}
