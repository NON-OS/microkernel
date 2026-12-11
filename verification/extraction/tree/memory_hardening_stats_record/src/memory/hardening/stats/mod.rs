// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/memory/hardening/stats/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/memory/hardening/stats/record.rs"]
pub mod record;

#[path = "../../../../../../../../src/memory/hardening/stats/types.rs"]
pub mod types;

pub use types::HardeningStats;
