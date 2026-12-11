// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/buddy_alloc/` this crate reaches, each included by #[path].

pub mod stats;

pub mod types;

pub use stats::{AllocationStatistics};
pub use types::{AllocStats};
