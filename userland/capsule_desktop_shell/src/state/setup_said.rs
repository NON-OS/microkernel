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

//! When the shell says again that its setup is stuck on the same step: at
//! the first try, then after 64, 128, 256 tries and so on, doubling, up to
//! every 4096 tries (about 17 minutes at 250 ms a try), so a setup that
//! stays stuck for hours still says so without filling the log.

/// The tries between repeats grow to this and stay there.
pub const MOST: u32 = 4096;

/// Whether try `rounds` (0 the first on this step) says the step again.
pub fn said_again(rounds: u32) -> bool {
    match rounds {
        0 => true,
        r if r < 64 => false,
        r if r < MOST => r.is_power_of_two(),
        r => r % MOST == 0,
    }
}
