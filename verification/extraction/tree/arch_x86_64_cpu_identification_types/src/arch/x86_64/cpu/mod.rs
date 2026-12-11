// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/cpu/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/arch/x86_64/cpu/identification_types.rs"]
pub mod identification_types;

#[path = "../../../../../../../../src/arch/x86_64/cpu/vendor.rs"]
pub mod vendor;

pub use vendor::CpuVendor;
