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

//! ACPI I2C controllers and I2C-HID devices in the device broker: declares
//! clock, host resolution, record and report modules and re-exports
//! `register_acpi_i2c`.

pub(in crate::hardware::broker) mod clock;
mod hid_info;
mod hid_record;
mod host_id;
mod host_resolve;
mod record;
mod register;
mod report;
mod slots;

pub use register::register_acpi_i2c;
