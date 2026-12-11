// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/gdt/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/arch/x86_64/gdt/constants.rs"]
pub mod constants;

#[path = "../../../../../../../../src/arch/x86_64/gdt/guarded_stack.rs"]
pub mod guarded_stack;

#[path = "../../../../../../../../src/arch/x86_64/gdt/percpu_stacks.rs"]
pub mod percpu_stacks;

pub use constants::*;
