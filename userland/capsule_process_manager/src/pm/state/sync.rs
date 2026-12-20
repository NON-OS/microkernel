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

//! The rows held to the kernel table at every frame. The rates and the
//! histories are sampled once a second (refresh.rs), but which processes
//! exist is read again before each paint: when a pid has started or ended
//! since the rows were built, they are rebuilt from a fresh read, so no frame
//! draws a process the kernel no longer lists or misses one it does.

use alloc::vec;

use nonos_libc::slice::bytes::proc_stat_into;

use super::types::{ENTRY_LEN, HEADER_LEN, MAX_PROCS};
use super::State;

impl State {
    pub fn sync_rows(&mut self) {
        let mut buf = vec![0u8; HEADER_LEN + MAX_PROCS * ENTRY_LEN];
        let written = proc_stat_into(&mut buf[..]);
        if written <= 0 {
            // A refused read with rows up: the refresh empties them and says why.
            if !self.rows.is_empty() {
                self.refresh();
            }
            return;
        }
        let count = (written as usize).min(MAX_PROCS);
        // A row's pid is its first field, a little-endian u32.
        let pid = |i: usize| {
            let at = HEADER_LEN + i * ENTRY_LEN;
            u32::from_le_bytes([buf[at], buf[at + 1], buf[at + 2], buf[at + 3]])
        };
        let listed = |p: u32| (0..count).any(|i| pid(i) == p);
        if count != self.rows.len() || !self.rows.iter().all(|r| listed(r.pid)) {
            self.refresh();
        }
    }
}
