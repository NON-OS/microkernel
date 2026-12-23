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
//! When failed dials give up on the guard. A dial net.core refused because
//! it had no link or no route never left this machine and says nothing about
//! the guard, so it is not counted; every other failure is.

/// Counted failures before the guard is replaced.
pub const GUARD_ATTEMPTS: u8 = 3;

/// The guard's counted failures after a dial that failed, `network_down`
/// when net.core had no link or no route for it.
pub fn after_failure(failures: u8, network_down: bool) -> u8 {
    if network_down {
        failures
    } else {
        failures.saturating_add(1)
    }
}

/// Whether the guard has failed often enough to be replaced.
pub fn exhausted(failures: u8) -> bool {
    failures >= GUARD_ATTEMPTS
}
