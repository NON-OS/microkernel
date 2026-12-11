// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/mmio/` this crate reaches, each included by #[path].

pub mod stats;

pub mod types;

pub use stats::{MmioStats};
pub use types::{MmioStatsSnapshot};
