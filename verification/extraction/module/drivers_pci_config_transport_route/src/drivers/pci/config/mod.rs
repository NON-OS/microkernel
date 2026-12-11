// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/drivers/pci/config/` this crate reaches, each included by #[path].

pub mod transport;

pub use transport::ecam::{EcamWindow};
