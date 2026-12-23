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

//! Which capsules a boot profile does not start, as the spawn gate of the
//! kernel asks it. `refused` is visible to this module and below, so its
//! tests sit here.

#[path = "../../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs"]
pub mod profile_refuse;

#[path = "../../../src/kernel_core/process_spawn/capsule_spawn/runner/setup_refuse.rs"]
pub mod setup_refuse;

#[cfg(test)]
#[path = "tests/setup.rs"]
mod setup_tests;
#[cfg(test)]
#[path = "tests/spawn.rs"]
mod tests;
