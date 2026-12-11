// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/mmio/` this crate reaches, each included by #[path].

pub mod ordering;

#[path = "../../../../../../../src/memory/mmio/stats/mod.rs"]
pub mod stats;

pub mod types;

pub use ordering::{Mmio};
pub use stats::{MmioStats, MMIO_STATS};
pub use types::{MmioStatsSnapshot};
