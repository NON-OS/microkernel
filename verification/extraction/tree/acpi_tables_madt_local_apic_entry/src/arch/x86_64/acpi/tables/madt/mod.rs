// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/acpi/tables/madt/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/tables/madt/header.rs"]
pub mod header;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/tables/madt/local_apic_entry.rs"]
pub mod local_apic_entry;

pub use header::{madt_flags, Madt, MadtEntryHeader};
