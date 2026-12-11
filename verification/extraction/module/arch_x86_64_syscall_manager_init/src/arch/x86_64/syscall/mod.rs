// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/syscall/` this crate reaches, each included by #[path].

pub mod manager;

#[path = "../../../../../../../../src/arch/x86_64/syscall/msr.rs"]
pub mod msr;

#[path = "../../../../../../../../src/arch/x86_64/syscall/msr_regs.rs"]
pub mod msr_regs;

#[path = "../../../../../../../../src/arch/x86_64/syscall/msr_star.rs"]
pub mod msr_star;

pub use manager::init;
