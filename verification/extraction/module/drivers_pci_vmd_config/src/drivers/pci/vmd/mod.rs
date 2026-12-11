// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/drivers/pci/vmd/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/drivers/pci/vmd/config.rs"]
pub mod config;

pub mod domain;

#[path = "../../../../../../../../src/drivers/pci/vmd/registry.rs"]
pub mod registry;

pub use registry::{dma_requester, domain_count};
