// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/` this crate reaches, each included by #[path].

pub mod addr;

pub mod encryption;

pub use addr::{PhysAddr};
