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

//! `seed_hardware_broker`: fills the broker from the PCI scan and described
//! devices; on x86-64 also reports AER, closes ACS switches and registers
//! the i8042, ACPI I2C, GPIO and SCI; then the boot framebuffer.

use crate::sys::serial;

pub(super) fn seed_hardware_broker() {
    let devices = match crate::drivers::pci::manager::scan_and_collect_safe() {
        Ok(v) => v,
        Err(_) => {
            serial::println(b"[NONOS] PCI scan failed; broker table empty");
            return;
        }
    };
    crate::hardware::broker::init_from_pci(&devices);
    // After, since the PCI table replaces whatever was there.
    let _ = crate::arch::publish_described_devices();
    #[cfg(target_arch = "x86_64")]
    {
        crate::bus::pci::report_aer(&devices);
        // Before any claim: a switch port closed now, or its devices one group.
        crate::arch::iommu::acs::close_switches(&devices);
    }
    // The i8042 sits on x86 port I/O, which no other architecture has: its
    // records anywhere else would name ports that do not exist.
    #[cfg(target_arch = "x86_64")]
    let _ = crate::hardware::broker::register_legacy_platform_devices();
    crate::hardware::broker::register_boot_framebuffer();
    // Firmware-described I2C and GPIO. ACPI names them in AML and only x86
    // firmware speaks it; an ARM board carries the same controllers in its
    // device tree, which the arch layer walks separately.
    #[cfg(target_arch = "x86_64")]
    {
        crate::hardware::broker::register_acpi_i2c();
        crate::hardware::broker::register_acpi_gpio();
        let _ = crate::hardware::broker::acpi::register_sci();
        crate::hardware::broker::acpi::numa_refresh::refresh();
        crate::hardware::broker::acpi::sdev_posture::sdev_posture();
    }
    serial::println(b"[NONOS] hardware broker seeded");
}
