// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/acpi/aml/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/acpi/aml/power_devices.rs"]
pub mod power_devices;

#[path = "../../../../../../../../../src/arch/x86_64/acpi/aml/scan.rs"]
pub mod scan;

#[path = "../../../../../../../../../src/arch/x86_64/acpi/aml/sleep_obj.rs"]
pub mod sleep_obj;

#[path = "../../../../../../../../../src/arch/x86_64/acpi/aml/sleep_pkg.rs"]
pub mod sleep_pkg;
