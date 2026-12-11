// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/drivers/pci/constants/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/drivers/pci/constants/address_packing.rs"]
pub mod address_packing;

pub use address_packing::pci_config_address;
