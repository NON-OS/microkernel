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

//! Firmware memory-map region type codes: usable, reserved, ACPI reclaim,
//! ACPI NVS and MMIO.

pub const FIRMWARE_REGION_USABLE: u32 = 1;
pub const FIRMWARE_REGION_RESERVED: u32 = 2;
pub const FIRMWARE_REGION_ACPI_RECLAIM: u32 = 3;
pub const FIRMWARE_REGION_ACPI_NVS: u32 = 4;
pub const FIRMWARE_REGION_MMIO: u32 = 7;
