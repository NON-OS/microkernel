// NONOS Operating System (AGPL-3.0-or-later)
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
// Its parsers are pub(super), reached only by the proofs nested inside it.
#[cfg(test)]
pub mod gpio_enumerate;
