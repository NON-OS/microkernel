// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../src/drivers/pci/vmd/config.rs"]
pub mod config;

pub mod domain;

#[path = "../../../../../../../../src/drivers/pci/vmd/registry.rs"]
pub mod registry;

pub use registry::{dma_requester, domain_count};
