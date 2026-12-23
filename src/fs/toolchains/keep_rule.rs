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

//! When the toolchain list asks the block layer for another pass (keep.rs),
//! pure, so `kernel_proofs` holds it. A pass reads the table of every disk,
//! and vfs asks for the list on every lookup of `/toolchains`, so a pass
//! that keeps nothing waits longer before the next, and the boot asks at
//! most `TRIES` times.

/// Passes a boot asks for at most.
pub(crate) const TRIES: u32 = 10;
/// The wait after the first pass that kept nothing, in milliseconds.
pub(crate) const FIRST_MS: u64 = 1_000;
/// The longest wait between two passes.
pub(crate) const MOST_MS: u64 = 64_000;

/// The wait after `tries` passes: `FIRST_MS` doubled per pass past the
/// first, never past `MOST_MS`.
pub(crate) fn wait_after(tries: u32) -> u64 {
    let doubled = tries.saturating_sub(1).min(16);
    FIRST_MS.checked_shl(doubled).map_or(MOST_MS, |w| w.min(MOST_MS))
}

/// Whether a pass may start at `now`, after `tries` passes that kept
/// nothing, the last started at `last` (uptime milliseconds).
pub(crate) fn may_ask(tries: u32, last: u64, now: u64) -> bool {
    tries == 0 || (tries < TRIES && last.checked_add(wait_after(tries)).is_some_and(|t| now >= t))
}
