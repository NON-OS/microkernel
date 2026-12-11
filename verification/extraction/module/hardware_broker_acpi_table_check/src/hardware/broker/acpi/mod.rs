// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/broker/acpi/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/hardware/broker/acpi/table_check.rs"]
pub mod table_check;

pub use table_check::TableError;
