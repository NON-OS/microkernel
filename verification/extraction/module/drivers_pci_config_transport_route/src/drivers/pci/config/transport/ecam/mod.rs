// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/drivers/pci/config/transport/ecam/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/drivers/pci/config/transport/ecam/window.rs"]
pub mod window;

pub use window::EcamWindow;
