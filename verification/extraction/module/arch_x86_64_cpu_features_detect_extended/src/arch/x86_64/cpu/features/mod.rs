// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/cpu/features/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/cpu/features/detect_extended.rs"]
pub mod detect_extended;

#[path = "../../../../../../../../../src/arch/x86_64/cpu/features/types.rs"]
pub mod types;

#[path = "../../../../../../../../../src/arch/x86_64/cpu/features/types_struct.rs"]
pub mod types_struct;

pub use detect_extended::{detect_extended_ecx, detect_extended_edx};
pub use types::CpuFeatures;
