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

//! Advisory whole-file locks, as flock(2) keeps them: held by an open handle,
//! shared by any number of handles or exclusive to one, and let go when the
//! handle closes or its process ends, since both drop the handle. A handle
//! may change its own lock either way; nothing waits here, so a lock another
//! handle holds is refused and the caller asks again.

use super::types::{Store, StoreError, StoreResult};

/// What a handle holds of its file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    Unlocked,
    Shared,
    Exclusive,
}

/// Whether `want` must wait for what the other handles of the file hold: an
/// exclusive lock for any lock at all, and any lock for an exclusive one.
pub fn conflicts(want: Lock, others: impl IntoIterator<Item = Lock>) -> bool {
    others.into_iter().any(|held| {
        !matches!(
            (want, held),
            (Lock::Unlocked, _) | (_, Lock::Unlocked) | (Lock::Shared, Lock::Shared)
        )
    })
}

impl Store {
    /// Set the lock of handle `fd` to `want`, or WouldBlock while another handle
    /// on the same file holds one that conflicts.
    pub fn lock(&mut self, fd: u32, owner_pid: u32, want: Lock) -> StoreResult<()> {
        let file = self.entry(fd, owner_pid)?.file_idx;
        let at = self.slot_of(fd).ok_or(StoreError::BadFd)?;
        let others = self
            .fds
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != at)
            .filter_map(|(_, e)| e.as_ref())
            .filter(|e| e.file_idx == file)
            .map(|e| e.lock);
        if conflicts(want, others) {
            return Err(StoreError::WouldBlock);
        }
        if let Some(entry) = self.slot_mut(fd, owner_pid)?.as_mut() {
            entry.lock = want;
        }
        Ok(())
    }
}
