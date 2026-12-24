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

//! The compositor's pid, as the pointer's moves are sent to it. It was
//! looked up once and kept: a compositor that restarted has a new pid, and
//! every move after went to the old one, so the drawn pointer stood still
//! until the router restarted. A send that fails forgets the pid, and it is
//! asked again every `ASK_EVERY` sends, so a pid handed to another process
//! is not kept either. No crate paths here, so the host proofs mount this
//! file as it is.

use core::sync::atomic::{AtomicU32, Ordering};

/// Sends between two lookups while every send goes through.
pub const ASK_EVERY: u32 = 512;

pub struct PidCache {
    pid: AtomicU32,
    sends: AtomicU32,
}

impl PidCache {
    pub const fn new() -> Self {
        Self { pid: AtomicU32::new(0), sends: AtomicU32::new(0) }
    }

    /// The pid to send to: the one kept, or what `lookup` finds when none
    /// is kept or it is time to ask again.
    pub fn pid(&self, lookup: impl FnOnce() -> Option<u32>) -> Option<u32> {
        let kept = self.pid.load(Ordering::Relaxed);
        let sends = self.sends.fetch_add(1, Ordering::Relaxed);
        if kept != 0 && sends % ASK_EVERY != ASK_EVERY - 1 {
            return Some(kept);
        }
        let found = lookup()?;
        self.pid.store(found, Ordering::Relaxed);
        Some(found)
    }

    /// How the send to the pid went: one that failed forgets it.
    pub fn sent(&self, ok: bool) {
        if !ok {
            self.pid.store(0, Ordering::Relaxed);
        }
    }
}

impl Default for PidCache {
    fn default() -> Self {
        Self::new()
    }
}
