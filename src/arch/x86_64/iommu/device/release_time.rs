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

//! How long the release of one device took, and whether that is worth a
//! line: waiting for the VT-d state, clearing its context entry, and the
//! invalidation on every unit. A release over `SLOW_MS` is said once, with
//! each step in milliseconds, so a boot where another device went quiet
//! beside a release names the step that held it. Pure, so the proofs read it.

/// A release taking longer than this is said.
pub const SLOW_MS: u64 = 100;

/// The steps of one release, in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Took {
    pub lock_ms: u64,
    pub context_ms: u64,
    pub invalidate_ms: u64,
}

impl Took {
    /// From the clock read at the start, once the state was held, once the
    /// entry was cleared and once the units were invalidated.
    pub const fn between(began: u64, held: u64, cleared: u64, done: u64) -> Self {
        Self {
            lock_ms: held.saturating_sub(began),
            context_ms: cleared.saturating_sub(held),
            invalidate_ms: done.saturating_sub(cleared),
        }
    }

    pub const fn total(&self) -> u64 {
        self.lock_ms.saturating_add(self.context_ms).saturating_add(self.invalidate_ms)
    }

    /// Whether the release is said.
    pub const fn slow(&self) -> bool {
        self.total() > SLOW_MS
    }
}
