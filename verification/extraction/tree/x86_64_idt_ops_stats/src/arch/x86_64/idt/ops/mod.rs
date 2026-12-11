// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/idt/ops/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/idt/ops/stats.rs"]
pub mod stats;

pub use stats::{get_stats, get_vector_count, IdtStats};
