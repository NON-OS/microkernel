// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/block_device/` this crate reaches, each included by #[path].

pub mod gpt;

pub use gpt::{Extent, Places};
