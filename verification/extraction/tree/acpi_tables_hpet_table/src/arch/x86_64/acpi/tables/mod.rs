// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/acpi/tables/` this crate reaches, each included by #[path].

pub mod hpet;

#[path = "../../../../../../../../../src/arch/x86_64/acpi/tables/sdt/mod.rs"]
pub mod sdt;

pub use hpet::*;
pub use sdt::*;
