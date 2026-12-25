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
//! Any bytes as a firmware table at the gate before the ACPI capsule
//! (src/hardware/broker/acpi/table_check.rs), under its own name and the
//! names of the tables the capsule reads, and made whole to reach past the
//! checks: see src/acpi_tables/gate_check.rs. Seeds in seeds/acpi_table_gate.

#![no_main]

#[path = "../../../../src/arch/x86_64/acpi/tables/sdt/entry_count.rs"]
mod entry_count;
#[path = "../../src/acpi_tables/gate_check.rs"]
mod gate_check;
#[path = "../../../../src/hardware/broker/acpi/table_check.rs"]
mod table_check;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    gate_check::check(data);
});
