// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../../src/arch/x86_64/acpi/tables/rsdp_base.rs"]
pub mod rsdp_base;

pub use rsdp_base::{Rsdp, BIOS_ROM_SIZE, BIOS_ROM_START, EBDA_PTR_ADDR, RSDP_ALIGNMENT, RSDP_SIGNATURE};
