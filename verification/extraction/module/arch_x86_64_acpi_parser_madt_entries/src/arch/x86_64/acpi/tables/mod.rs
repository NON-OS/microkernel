// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/acpi/tables/` this crate reaches, each included by #[path].

pub mod fadt;

#[path = "../../../../../../../../../src/arch/x86_64/acpi/tables/madt/mod.rs"]
pub mod madt;

pub mod sdt;

pub use fadt::*;
pub use madt::*;
pub use sdt::*;
