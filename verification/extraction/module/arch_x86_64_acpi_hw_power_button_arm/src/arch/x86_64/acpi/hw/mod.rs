// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/acpi/hw/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/acpi/hw/fadt_decode.rs"]
pub mod fadt_decode;

#[path = "../../../../../../../../../src/arch/x86_64/acpi/hw/gas.rs"]
pub mod gas;

#[path = "../../../../../../../../../src/arch/x86_64/acpi/hw/power_button_arm.rs"]
pub mod power_button_arm;

#[path = "../../../../../../../../../src/arch/x86_64/acpi/hw/sleep.rs"]
pub mod sleep;
