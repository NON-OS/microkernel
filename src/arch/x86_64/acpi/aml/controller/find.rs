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

//! `find_i2c_controller_devices`: the device scopes in one AML block whose
//! `_HID` names an LPSS I2C host controller.

use alloc::vec::Vec;

use crate::arch::x86_64::acpi::aml::scan::{find_devices, DeviceScope};

use super::hid_match::hid_is_i2c_controller;

/// Locate the LPSS I2C host controllers declared in an AML block.
pub fn find_i2c_controller_devices(aml: &[u8]) -> Vec<DeviceScope<'_>> {
    find_devices(aml, hid_is_i2c_controller)
}
