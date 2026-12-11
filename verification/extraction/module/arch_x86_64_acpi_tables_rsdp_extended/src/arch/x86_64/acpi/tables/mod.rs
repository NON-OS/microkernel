// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/acpi/tables/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/acpi/tables/rsdp_base.rs"]
pub mod rsdp_base;

#[path = "../../../../../../../../../src/arch/x86_64/acpi/tables/rsdp_extended.rs"]
pub mod rsdp_extended;

pub use rsdp_base::{Rsdp, BIOS_ROM_SIZE, BIOS_ROM_START, EBDA_PTR_ADDR, RSDP_ALIGNMENT, RSDP_SIGNATURE};
pub use rsdp_extended::RsdpExtended;
