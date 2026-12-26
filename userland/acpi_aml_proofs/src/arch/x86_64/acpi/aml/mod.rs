// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel's AML readers, mounted by path: the namespace scan, `_CRS`
//! descriptors, sleep packages, power devices, thermal zones, and the I2C
//! and GPIO controller parts that read only bytes. `device_scopes` lends
//! the scan's `_HID` and `_CRS` readers to the fuzz target.

#[cfg(test)]
#[path = "../../../../../../../src/arch/x86_64/acpi/aml/block_len.rs"]
pub mod block_len;
#[path = "../../../../../../../src/arch/x86_64/acpi/aml/crs/mod.rs"]
pub mod crs;
#[path = "../../../../../../../src/arch/x86_64/acpi/aml/power_devices.rs"]
pub mod power_devices;
#[path = "../../../../../../../src/arch/x86_64/acpi/aml/scan.rs"]
pub mod scan;
#[path = "../../../../../../../src/arch/x86_64/acpi/aml/sleep_obj.rs"]
pub mod sleep_obj;
#[path = "../../../../../../../src/arch/x86_64/acpi/aml/sleep_pkg.rs"]
mod sleep_pkg;
#[path = "../../../../../../../src/arch/x86_64/acpi/aml/thermal_zones.rs"]
pub mod thermal_zones;
#[path = "../../../../../../../src/arch/x86_64/acpi/aml/types/mod.rs"]
pub mod types;

pub mod controller;
// Its parsers are pub(super): the proofs nested inside it reach them all,
// and the fuzz target the two it lends.
pub mod gpio_enumerate;

/// Every device scope the scan finds in `aml`, whatever its `_HID`.
pub fn device_scopes(aml: &[u8]) -> alloc::vec::Vec<scan::DeviceScope<'_>> {
    scan::find_devices(aml, |_| true)
}
