// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../src/arch/x86_64/boot/constants.rs"]
pub mod constants;

#[path = "../../../../../../../../src/arch/x86_64/boot/constants_cr.rs"]
pub mod constants_cr;

#[path = "../../../../../../../../src/arch/x86_64/boot/constants_msr.rs"]
pub mod constants_msr;

#[path = "../../../../../../../../src/arch/x86_64/boot/constants_segments.rs"]
pub mod constants_segments;

#[path = "../../../../../../../../src/arch/x86_64/boot/constants_stack.rs"]
pub mod constants_stack;

#[path = "../../../../../../../../src/arch/x86_64/boot/constants_xcr.rs"]
pub mod constants_xcr;

#[path = "../../../../../../../../src/arch/x86_64/boot/cpu_ops/mod.rs"]
pub mod cpu_ops;

pub use constants::{KERNEL_CS, KERNEL_DS, TSS_SEL, USER_CS, USER_DS};
