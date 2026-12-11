// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/buddy_alloc/stats/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/buddy_alloc/stats/record.rs"]
pub mod record;

#[path = "../../../../../../../../src/memory/buddy_alloc/stats/types.rs"]
pub mod types;

pub use types::AllocationStatistics;
