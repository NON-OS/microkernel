// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/acpi/aml/` this crate reaches, each included by #[path].

pub mod gpio_enumerate;

#[path = "../../../../../../../../../src/arch/x86_64/acpi/aml/scan.rs"]
pub mod scan;
