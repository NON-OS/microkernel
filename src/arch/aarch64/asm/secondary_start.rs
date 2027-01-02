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

//! Entry symbols for secondary CPUs, defined in assembly: the CPU_ON entry
//! point and the address a spin-table CPU is released to.

extern "C" {
    /// x0: the record of the CPU, by physical address (`start_step.h`).
    pub fn _aarch64_secondary_start();
    /// Where a spin-table CPU is released to (`spin_table_start.S`).
    pub fn _aarch64_spin_table_start();
}
