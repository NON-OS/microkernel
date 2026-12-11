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

//! The file calls whose checks are mounted over the host guest.

#[path = "../../../../../capsule_linux/src/linux/file/calls/size/ahead.rs"]
pub mod ahead;
#[cfg(test)]
mod ahead_tests;
pub mod openat2;
/* The answer of Linux to a struct open_how, to hold the checks to. */
pub mod how_linux;
#[cfg(test)]
mod openat2_bound_tests;
#[cfg(test)]
mod openat2_slow_tests;
#[cfg(test)]
mod openat2_tests;
