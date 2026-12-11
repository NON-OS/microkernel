// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/time/tsc/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/time/tsc/cpuid_ops.rs"]
pub mod cpuid_ops;

pub use cpuid_ops::{cpuid, cpuid_max_extended_leaf, cpuid_max_leaf};
