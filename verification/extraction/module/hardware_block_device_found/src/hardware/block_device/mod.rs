// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/block_device/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/hardware/block_device/error.rs"]
pub mod error;

#[path = "../../../../../../../src/hardware/block_device/found.rs"]
pub mod found;

pub mod gpt;

pub use error::BlockDeviceError;
pub use gpt::{Extent, Places};
