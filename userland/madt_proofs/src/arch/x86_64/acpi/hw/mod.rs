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

//! The hardware decoders the ACPI data and the MADT rules use, mounted as
//! shipped.

#[path = "../../../../../../../src/arch/x86_64/acpi/hw/fadt_decode.rs"]
pub mod fadt_decode;

#[path = "../../../../../../../src/arch/x86_64/acpi/hw/gas.rs"]
pub mod gas;

#[path = "../../../../../../../src/arch/x86_64/acpi/hw/madt_cpu.rs"]
pub mod madt_cpu;
