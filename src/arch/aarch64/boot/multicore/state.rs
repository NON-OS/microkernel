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

//! The roll of this machine: how many CPUs are running, and which the kernel
//! went on without.

use super::super::stack::MAX_CPUS;
use super::roll::Roll;

pub(super) static ROLL: Roll<MAX_CPUS> = Roll::new();

/// The boot CPU, which never checks in, and every secondary that has.
pub fn online_cpu_count() -> u32 {
    1 + ROLL.up()
}

/// Whether the kernel went on without the CPU at roster index `index`: it is
/// off, or parked with its interrupts masked.
pub fn is_left_out(index: usize) -> bool {
    ROLL.is_left_out(index)
}
