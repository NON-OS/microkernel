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

//! Any bytes as a `_CRS` value: the touchpad and controller readers never
//! panic, a slave address fits seven bits, and a controller window read from
//! a Memory32Fixed descriptor has a base that is not zero and fits 32 bits.

#![no_main]

use acpi_aml_proofs::arch::x86_64::acpi::aml::controller::parse_controller_crs;
use acpi_aml_proofs::arch::x86_64::acpi::aml::crs::parse_crs;
use acpi_aml_proofs::arch::x86_64::acpi::aml::types::{I2cHidDevice, LpssController};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let mut dev = I2cHidDevice::new(*b"PNP0C50\0");
    parse_crs(data, &mut dev);
    assert!(dev.slave_addr <= 0x7F, "slave address {:#x}", dev.slave_addr);
    let mut ctl = LpssController::new(*b"INT33C2\0");
    parse_controller_crs(data, &mut ctl);
    if ctl.mmio_size != 0 {
        assert!(
            ctl.mmio_base != 0 && ctl.mmio_base <= u64::from(u32::MAX),
            "base {:#x}",
            ctl.mmio_base
        );
    }
});
