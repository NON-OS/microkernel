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

//! `CpuTopology`: packages, cores per package, threads per core, logical
//! and physical counts, and the SMT and core APIC id field widths.

#[derive(Debug, Clone, Copy, Default)]
pub struct CpuTopology {
    pub packages: u16,
    pub cores_per_package: u16,
    pub threads_per_core: u16,
    pub logical_processors: u16,
    pub physical_cores: u16,
    pub smt_width: u8,
    pub core_width: u8,
}
