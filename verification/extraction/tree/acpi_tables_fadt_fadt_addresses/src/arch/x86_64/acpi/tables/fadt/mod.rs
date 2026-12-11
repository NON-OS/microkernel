// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/acpi/tables/fadt/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/tables/fadt/fadt_addresses.rs"]
pub mod fadt_addresses;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/tables/fadt/fadt_struct.rs"]
pub mod fadt_struct;
