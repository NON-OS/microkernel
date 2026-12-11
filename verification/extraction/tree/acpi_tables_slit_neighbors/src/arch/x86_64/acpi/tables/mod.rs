// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/acpi/tables/` this crate reaches, each included by #[path].

pub mod sdt;

pub mod slit;

pub use sdt::*;
pub use slit::*;
