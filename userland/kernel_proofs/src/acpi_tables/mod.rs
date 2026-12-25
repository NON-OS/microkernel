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

/*
 * Which firmware tables the ACPI capsule may read, the checks a copy passes
 * first, and the count of entries after a header. The files are included by
 * path, as the kernel builds them.
 */

#[path = "../../../../src/arch/x86_64/acpi/tables/sdt/entry_count.rs"]
pub mod entry_count;
#[cfg(test)]
mod gate_check;
#[cfg(test)]
mod gate_seed_tests;
#[path = "../../../../src/hardware/broker/acpi/table_allow.rs"]
pub mod table_allow;
#[path = "../../../../src/hardware/broker/acpi/table_check.rs"]
pub mod table_check;

#[cfg(test)]
mod profile_tests;
#[cfg(test)]
mod raw_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_allow;
