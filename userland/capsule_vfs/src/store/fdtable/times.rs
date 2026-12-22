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

//! The three times of a file: last access, last modification and birth. Access is
//! kept relatime, as Linux mounts by default: a read moves it only when it
//! is not newer than the modification, or a day old, so reading costs no
//! store write. Birth is stamped once, when the name is made, and nothing
//! sets it. OP_SETTIMES sets access and modification as utimensat does.

use super::types::{Store, StoreError, StoreResult};

/// How stale an access time may grow before a read refreshes it anyway.
const DAY_MS: u64 = 86_400_000;

/// The times of a file in unix milliseconds; 0 where the store had no clock yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Times {
    pub accessed: u64,
    pub modified: u64,
    pub born: u64,
}

/// Whether a read at `now` moves an access time, by the rule of the relatime.
pub fn relatime_due(accessed: u64, modified: u64, now: u64) -> bool {
    accessed <= modified || now.saturating_sub(accessed) >= DAY_MS
}

impl Store {
    pub fn times(&self, path: &str) -> StoreResult<Times> {
        if let Some(rel) = crate::pkg::rel(path) {
            // The drive keeps no times: each reads as 0, as an unknown one does.
            return self.pkg.stat(rel).map(|_| Times { accessed: 0, modified: 0, born: 0 });
        }
        if crate::store::toolchains::under(path) {
            return self.bundles.stat(path).map(|_| Times { accessed: 0, modified: 0, born: 0 });
        }
        let f = &self.files[self.find(path).ok_or(StoreError::NotFound)?];
        Ok(Times { accessed: f.atime, modified: f.mtime, born: f.btime })
    }

    /// Set the access and modification times, each left as it is when None.
    pub fn set_times(
        &mut self,
        path: &str,
        accessed: Option<u64>,
        modified: Option<u64>,
    ) -> StoreResult<()> {
        let idx = self.find(path).ok_or(StoreError::NotFound)?;
        let f = &mut self.files[idx];
        f.atime = accessed.unwrap_or(f.atime);
        f.mtime = modified.unwrap_or(f.mtime);
        Ok(())
    }

    /// A read of file `idx` happened now.
    pub(super) fn note_read(&mut self, idx: usize) {
        let now = super::time::now_ms();
        let f = &mut self.files[idx];
        if relatime_due(f.atime, f.mtime, now) {
            f.atime = now;
        }
    }
}
