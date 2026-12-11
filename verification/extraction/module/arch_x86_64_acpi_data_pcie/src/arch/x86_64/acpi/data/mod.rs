// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/acpi/data/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/acpi/data/pcie.rs"]
pub mod pcie;

pub use pcie::PcieSegment;
