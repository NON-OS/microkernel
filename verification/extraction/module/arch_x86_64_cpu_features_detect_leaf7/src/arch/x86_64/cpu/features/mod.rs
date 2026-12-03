// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../../src/arch/x86_64/cpu/features/detect_leaf7.rs"]
pub mod detect_leaf7;

#[path = "../../../../../../../../../src/arch/x86_64/cpu/features/types.rs"]
pub mod types;

#[path = "../../../../../../../../../src/arch/x86_64/cpu/features/types_struct.rs"]
pub mod types_struct;

pub use detect_leaf7::{detect_leaf7_ebx, detect_leaf7_ecx, detect_leaf7_edx};
pub use types::CpuFeatures;
