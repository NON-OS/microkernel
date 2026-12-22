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

//! The AML decoders the ACPI data types name, mounted as shipped.

#[path = "../../../../../../../src/arch/x86_64/acpi/aml/power_devices.rs"]
pub mod power_devices;

#[path = "../../../../../../../src/arch/x86_64/acpi/aml/scan.rs"]
pub mod scan;

#[path = "../../../../../../../src/arch/x86_64/acpi/aml/sleep_obj.rs"]
pub mod sleep_obj;
#[path = "../../../../../../../src/arch/x86_64/acpi/aml/sleep_pkg.rs"]
mod sleep_pkg;
