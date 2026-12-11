// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/cpu/features/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/cpu/features/detect_leaf1.rs"]
pub mod detect_leaf1;

#[path = "../../../../../../../../../src/arch/x86_64/cpu/features/types.rs"]
pub mod types;

#[path = "../../../../../../../../../src/arch/x86_64/cpu/features/types_struct.rs"]
pub mod types_struct;

pub use detect_leaf1::{detect_leaf1_ecx, detect_leaf1_edx};
pub use types::CpuFeatures;
