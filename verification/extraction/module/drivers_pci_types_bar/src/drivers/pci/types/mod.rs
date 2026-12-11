// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/drivers/pci/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/drivers/pci/types/bar.rs"]
pub mod bar;

pub use bar::PciBar;
