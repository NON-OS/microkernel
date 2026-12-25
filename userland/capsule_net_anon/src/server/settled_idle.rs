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

//! How long the serve loop sleeps once Tor is up and has nothing to do: a
//! link open, every circuit it wants built, no stream, lookup or directory
//! fetch under way. Kept free of the capsule so the host proofs run it.
//!
//! Waking every `IDLE_MS` then only finds nothing to do, five times a
//! second for as long as the machine is on. A request still wakes the loop
//! at once, and the idle work runs before it is served, so what came in on
//! the link meanwhile is read first; only the looks with nothing to find
//! go.

/// The wait while settled: one look a second.
pub const SETTLED_MS: u64 = 1_000;

/// The wait for a loop that would otherwise wait `idle_ms`: `SETTLED_MS`
/// when `settled`, else `idle_ms`.
pub fn wait(settled: bool, idle_ms: u64) -> u64 {
    if settled {
        SETTLED_MS
    } else {
        idle_ms
    }
}
