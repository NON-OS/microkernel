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

//! When a refused persist is said. An amnesic boot refuses every persist,
//! and a program that asks on a timer filled the console with the same line.
//! Each program's first refusal of the boot is said, naming its pid; after
//! that its refusals are counted, and the count is said at the 100th, the
//! 1000th and each power of ten on, so one that never stops asking is seen.

/// Whether the refusal that brings a program's count to `n` is said.
pub const fn said_at(n: u64) -> bool {
    if n == 1 {
        return true;
    }
    let mut ten: u64 = 100;
    while ten < n {
        match ten.checked_mul(10) {
            Some(next) => ten = next,
            None => return false,
        }
    }
    ten == n
}
