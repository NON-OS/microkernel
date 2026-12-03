// NONOS Operating System (AGPL-3.0-or-later)

pub mod fadt;

#[path = "../../../../../../../../../src/arch/x86_64/acpi/tables/madt/mod.rs"]
pub mod madt;

pub mod sdt;

pub use fadt::*;
pub use madt::*;
pub use sdt::*;
