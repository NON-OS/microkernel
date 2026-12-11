// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/drivers/pci/config/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/drivers/pci/config/check.rs"]
pub mod check;

pub use check::check;
