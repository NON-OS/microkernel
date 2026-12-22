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

//! One AML block in, its platform I2C host controllers out: the ACPI name
//! and MMIO base of each, so a touchpad's ResourceSource can be matched to
//! the controller the broker registers. Pure over the bytes.

use alloc::vec::Vec;

use super::configs::ids_of;
use super::names::buffer_or_method;
use super::walk::devices;
use crate::arch::x86_64::acpi::hid_id::is_i2c_host;

/// An I2C host controller the firmware declares as a platform device (AMD
/// AMDI0010, Intel Haswell/Broadwell INT33C2..), not as a PCI function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct I2cHostName {
    pub name: [u8; 4],
    pub hid: [u8; 8],
    pub mmio_base: u64,
}

/// The ACPI name and MMIO base of every platform I2C controller in `aml`, so
/// the ResourceSource of a touchpad can be matched to the controller record the
/// broker registers for the same window.
pub fn parse_platform_controllers(aml: &[u8]) -> Vec<I2cHostName> {
    let mut out = Vec::new();
    for node in devices(aml) {
        let Some(hid) = ids_of(node.body(aml), b"_HID").first().copied() else { continue };
        if !is_i2c_host(&hid) {
            continue;
        }
        let Some(crs) = buffer_or_method(node.body(aml), b"_CRS") else { continue };
        if let Some(base) = memory32_base(crs) {
            out.push(I2cHostName { name: node.name, hid, mmio_base: base });
        }
    }
    out
}

/// The base of the first Memory32Fixed (0x86) descriptor in `region`.
fn memory32_base(region: &[u8]) -> Option<u64> {
    let at = region.windows(3).position(|w| w == [0x86, 0x09, 0x00])?;
    let d = region.get(at + 3..at + 12)?;
    let base = u32::from_le_bytes([d[1], d[2], d[3], d[4]]);
    (base != 0).then_some(u64::from(base))
}
