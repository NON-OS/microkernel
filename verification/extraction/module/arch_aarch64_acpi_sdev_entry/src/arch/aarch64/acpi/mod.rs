// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/aarch64/acpi/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/arch/aarch64/acpi/le.rs"]
pub mod le;

#[path = "../../../../../../../../src/arch/aarch64/acpi/sdev_entry.rs"]
pub mod sdev_entry;
