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
//! How long the shell waits before its first frame for the policy store to
//! have back what was kept: the displays' colours, magnifier and scales are
//! then on the first lock screen. A store that never answers holds the
//! desktop, and the lock, no longer than `WAIT_MS`.

/// The longest wait before the first frame.
pub const WAIT_MS: i64 = 1500;
/// Between two asks.
const GAP_MS: u64 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The store has what was kept: put it back now.
    Replay,
    /// Ask again after this many milliseconds.
    Wait(u64),
    /// Draw without it.
    GoOn,
}

/// What to do `waited_ms` after the first ask: `ready` is None with no store
/// on this image, else whether it has what was kept.
pub fn step(ready: Option<bool>, waited_ms: i64) -> Step {
    match ready {
        None => Step::GoOn,
        Some(true) => Step::Replay,
        Some(false) if (0..WAIT_MS).contains(&waited_ms) => Step::Wait(GAP_MS),
        Some(false) => Step::GoOn,
    }
}
