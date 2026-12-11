// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/drivers/pci/` this crate reaches, each included by #[path].

pub mod config;

#[path = "../../../../../../../src/drivers/pci/constants/mod.rs"]
pub mod constants;

#[path = "../../../../../../../src/drivers/pci/error.rs"]
pub mod error;

#[path = "../../../../../../../src/drivers/pci/error_kinds.rs"]
pub mod error_kinds;

pub mod types;

pub use error::{PciError, Result};
pub use types::{PciAddress};
