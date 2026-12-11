// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/drivers/pci/vmd/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/drivers/pci/vmd/cfgbar.rs"]
pub mod cfgbar;

#[path = "../../../../../../../../src/drivers/pci/vmd/domain/mod.rs"]
pub mod domain;
