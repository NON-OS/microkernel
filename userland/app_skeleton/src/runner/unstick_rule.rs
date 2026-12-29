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

//! When a window asks for new buffers by itself. A present with no answer
//! holds its buffer as the compositor's until a release says otherwise
//! (swapchain_turns.rs); a compositor that dropped that present never
//! releases it, and a window of two buffers then has none to draw in until
//! its next binding. Held `HELD_MS` with no release, the window takes a new
//! binding, the old buffers given up as a whole, at most once every
//! `EVERY_MS`. Pure, so the proofs read it.

/// How long a present may hold its buffer with no release before the
/// window asks for fresh ones: many of the compositor's frames.
pub const HELD_MS: i64 = 3_000;

/// The least time between two such asks, so a compositor that answers no
/// call at all is asked no more than that.
pub const EVERY_MS: i64 = 5_000;

#[derive(Clone, Copy, Default)]
pub struct Unstick {
    /// Uptime when a held buffer was first seen, None while none is.
    since: Option<i64>,
    /// Uptime of the last ask.
    last: Option<i64>,
}

impl Unstick {
    /// Whether to ask for a new binding at `now`, a buffer `held` or not.
    pub fn due(&mut self, held: bool, now: i64) -> bool {
        if !held {
            self.since = None;
            return false;
        }
        let since = *self.since.get_or_insert(now);
        if now.saturating_sub(since) < HELD_MS {
            return false;
        }
        if self.last.is_some_and(|last| now.saturating_sub(last) < EVERY_MS) {
            return false;
        }
        self.last = Some(now);
        true
    }
}
