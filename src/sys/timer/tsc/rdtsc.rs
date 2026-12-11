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

//! `rdtsc`: reads the architecture free-running cycle counter through the
//! arch boundary.

/// The CPU free-running cycle counter.
///
/// Named for the x86 instruction this used to be, because the timer code above
/// reads in those terms. The counter itself comes from the arch boundary and is
/// whatever the equivalent of that architecture is.
#[inline]
pub fn rdtsc() -> u64 {
    crate::arch::read_time_counter()
}
