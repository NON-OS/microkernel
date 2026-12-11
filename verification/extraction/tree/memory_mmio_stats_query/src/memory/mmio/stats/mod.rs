// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/mmio/stats/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/mmio/stats/query.rs"]
pub mod query;

#[path = "../../../../../../../../src/memory/mmio/stats/types.rs"]
pub mod types;

pub use types::MmioStats;
