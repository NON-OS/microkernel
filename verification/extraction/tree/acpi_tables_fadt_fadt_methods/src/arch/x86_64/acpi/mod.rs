// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/acpi/` this crate reaches, each included by #[path].

pub mod tables;

pub use tables::{fadt_flags, AddressSpace, GenericAddress, PmProfile, SdtHeader};
