// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/drivers/pci/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/drivers/pci/types/header.rs"]
pub mod header;

pub use header::HeaderType;
