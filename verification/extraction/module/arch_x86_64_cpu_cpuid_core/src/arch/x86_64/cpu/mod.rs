// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../src/arch/x86_64/cpu/cpuid_core.rs"]
pub mod cpuid_core;

#[path = "../../../../../../../../src/arch/x86_64/cpu/cpuid_stats.rs"]
pub mod cpuid_stats;

pub use cpuid_stats::increment_calls;
