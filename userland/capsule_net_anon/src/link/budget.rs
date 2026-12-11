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

//! What the handshake after VERSIONS may spend: one deadline for all of it,
//! and a bound on the cells it reads past (NKA-2026-122). A relay that keeps
//! sending padding a little under the wait for one cell would otherwise
//! hold open(), and the serve loop that calls it, for as long as it likes.

/// The most AUTH_CHALLENGE, VPADDING and PADDING cells one handshake reads
/// past. A relay sends one AUTH_CHALLENGE and seldom any padding.
pub const MAX_IGNORED: u32 = 64;

pub struct Budget {
    end: i64,
    ignored: u32,
}

impl Budget {
    /// A budget of `total_ms` from `now`.
    pub fn new(now: i64, total_ms: i64) -> Self {
        Self { end: now.saturating_add(total_ms), ignored: 0 }
    }

    /// How long the next read may wait at `now`, or None once the time is
    /// spent, however many cells came within it.
    pub fn wait(&self, now: i64) -> Option<i64> {
        let left = self.end.saturating_sub(now);
        (left > 0).then_some(left)
    }

    /// Count one cell read past; false once more than MAX_IGNORED are.
    pub fn ignore(&mut self) -> bool {
        self.ignored = self.ignored.saturating_add(1);
        self.ignored <= MAX_IGNORED
    }
}
