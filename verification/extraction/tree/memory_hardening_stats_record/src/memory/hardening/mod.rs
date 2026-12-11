// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/hardening/` this crate reaches, each included by #[path].

pub mod stats;

pub use stats::HardeningStats;
