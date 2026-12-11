// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/acpi/parser/madt/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/parser/madt/entries.rs"]
pub mod entries;

#[path = "../../../../../../../../../../src/arch/x86_64/acpi/parser/madt/record.rs"]
pub mod record;

pub use entries::*;
