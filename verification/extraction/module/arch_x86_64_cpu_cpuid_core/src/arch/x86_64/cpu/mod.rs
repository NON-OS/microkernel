// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/cpu/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/arch/x86_64/cpu/cpuid_core.rs"]
pub mod cpuid_core;

#[path = "../../../../../../../../src/arch/x86_64/cpu/cpuid_stats.rs"]
pub mod cpuid_stats;

pub use cpuid_stats::increment_calls;
