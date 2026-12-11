// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/buddy_alloc/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/buddy_alloc/types/stats.rs"]
pub mod stats;

pub use stats::AllocStats;
