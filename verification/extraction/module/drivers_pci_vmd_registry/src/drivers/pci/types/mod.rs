// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/drivers/pci/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/drivers/pci/types/address.rs"]
pub mod address;

pub use address::PciAddress;
