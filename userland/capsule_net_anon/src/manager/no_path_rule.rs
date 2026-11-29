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
//! How long to wait after a whole consensus has been joined and still draws
//! no path, as a pure rule. That consensus is fetched again, but not at once:
//! refetching on the next turn downloads every microdescriptor again, and a
//! network on which no path can be drawn (no relay may be an exit, a guard or
//! a middle under the consensus's weights, or the machine has no random bytes
//! to draw with) gives the same answer each time. Refetching at once kept the
//! directory fetching for the whole of a seventy minute selftest. The wait
//! doubles from a minute to half an hour, which a new consensus, published
//! hourly, can still beat.
//!
//! No crate paths here, so the host proofs mount this file as it is.

/// The wait after the first whole join with no path, and the most any wait
/// grows to, in the manager's whole seconds.
pub const FIRST_SECONDS: u64 = 60;
pub const MOST_SECONDS: u64 = 30 * 60;

/// The wait after the `failed`th whole join in a row that drew no path,
/// counted from 1.
pub fn seconds(failed: u32) -> u64 {
    let doublings = failed.saturating_sub(1).min(16);
    (FIRST_SECONDS << doublings).min(MOST_SECONDS)
}
