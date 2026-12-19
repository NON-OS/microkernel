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

//! When find runs, read as text. The broker is seeded in one fixed
//! order: the PCI table first, the devices the firmware description names
//! (C's, on aarch64), its port windows and the legacy records (the i8042,
//! x86_64 alone) next, then the I2C and GPIO controllers of the firmware,
//! the SCI, the NUMA facts and the SDEV posture. Registering the
//! framebuffer, which finds who covers it, comes once it is mapped and its
//! window kept: before that it found no window and did nothing, so no GPU
//! claim ever took the scanout.

use super::glue_text::{body, code};

const SEED: &str = "kernel_core/init/platform/hardware_broker.rs";

const ORDER: &str = concat!(
    "crate::hardware::broker::init_from_pci(&devices);",
    "let_=crate::arch::publish_described_devices();",
    "#[cfg(target_arch=\"x86_64\")]{",
    "crate::bus::pci::report_aer(&devices);",
    "crate::arch::iommu::acs::close_switches(&devices);",
    "}",
    "#[cfg(target_arch=\"x86_64\")]",
    "let_=crate::hardware::broker::register_legacy_platform_devices();",
    "#[cfg(target_arch=\"x86_64\")]{",
    "crate::hardware::broker::register_acpi_i2c();",
    "crate::hardware::broker::register_acpi_gpio();",
    "let_=crate::hardware::broker::acpi::register_sci();",
    "crate::hardware::broker::acpi::numa_refresh::refresh();",
    "crate::hardware::broker::acpi::sdev_posture::sdev_posture();",
    "}",
);

#[test]
fn find_runs_once_the_pci_table_and_the_legacy_records_exist() {
    let src = code(SEED);
    let seed = body(&src, "pub(super)fnseed_hardware_broker(){");
    let scan = "letdevices=matchcrate::drivers::pci::manager::scan_and_collect_safe(){";
    assert!(seed.starts_with(scan), "a step before the scan");
    let at = seed.find(ORDER).expect("the seeding order changed");
    assert!(seed[..at].ends_with("return;}};"), "a step between the scan and the table");
    assert_eq!(seed.matches("init_from_pci(").count(), 1, "the table seeded twice");
}

#[test]
fn the_framebuffer_registers_after_the_broker_is_seeded_and_its_window_kept() {
    let src = code("kernel_core/init/entry/microkernel_init.rs");
    let seeded = src.find("crate::kernel_core::init::init_platform_baseline();").expect("seeded");
    let mapped = src.find("init_arch_framebuffer(handoff);").expect("mapped");
    let call = "crate::hardware::broker::register_boot_framebuffer();";
    let registered = src.find(call).expect("the framebuffer is never registered");
    assert!(seeded < mapped && mapped < registered, "registered before its window is kept");
    assert_eq!(src.matches("register_boot_framebuffer(").count(), 1, "registered twice");
    let seed = code(SEED);
    assert!(!seed.contains("register_boot_framebuffer("), "registered before the window is kept");
}
