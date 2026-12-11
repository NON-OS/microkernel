// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/mmio/` this crate reaches, each included by #[path].

pub mod stats;

pub use stats::{MmioStats};
