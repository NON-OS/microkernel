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

//! Any bytes as an AML block: the HID device, platform host, PCI host and
//! controller searches never panic, and every slave address they report
//! fits the seven bits of the I2cSerialBus field the kernel keeps.

#![no_main]

use acpi_aml_proofs::arch::x86_64::acpi::aml::controller::find_i2c_controller_devices;
use acpi_aml_proofs::arch::x86_64::acpi::devices::i2c::{
    parse_hid_devices, parse_pci_controllers, parse_platform_controllers,
};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    for d in parse_hid_devices(data) {
        assert!(d.slave_addr <= 0x7F, "slave address {:#x}", d.slave_addr);
    }
    let _ = parse_platform_controllers(data);
    let _ = parse_pci_controllers(data);
    let _ = find_i2c_controller_devices(data);
});
