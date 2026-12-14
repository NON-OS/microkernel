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

//! The end of one run of the boot self-test (tool_selftest.rs, ADR 0006,
//! the probe page). Fixed yields prove nothing of a run that ended, and a
//! start while one lives is EEXIST, so the self-test waits on the pid of
//! each run until it is no longer alive, at most `MAX_YIELDS` yields.

/// The most yields one run is waited for.
pub(super) const MAX_YIELDS: u32 = 64_000;

/// Yields until `alive` answers false, at most `MAX_YIELDS` times; whether
/// the run ended.
pub(super) fn ended(mut alive: impl FnMut() -> bool, mut yield_now: impl FnMut()) -> bool {
    for _ in 0..MAX_YIELDS {
        if !alive() {
            return true;
        }
        yield_now();
    }
    !alive()
}
