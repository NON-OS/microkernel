// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../../src/arch/x86_64/time/tsc/cpuid_ops.rs"]
pub mod cpuid_ops;

pub use cpuid_ops::{cpuid, cpuid_max_extended_leaf, cpuid_max_leaf};
