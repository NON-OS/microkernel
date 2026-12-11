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

//! The x86_64 early bring-up: ACPI and CPU table setup, the
//! `init_core_systems` sequence and, under a feature, a syscall MSR dump.

mod acpi_tables;
mod cpu_tables;
mod init_core_systems;
#[cfg(feature = "nonos-user-entry-proof")]
mod syscall_msrs;

pub use init_core_systems::init_core_systems;
