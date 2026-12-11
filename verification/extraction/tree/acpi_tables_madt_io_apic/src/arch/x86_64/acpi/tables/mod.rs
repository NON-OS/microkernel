// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/acpi/tables/` this crate reaches, each included by #[path].

pub mod madt;

pub mod sdt;

pub use madt::*;
pub use sdt::*;
