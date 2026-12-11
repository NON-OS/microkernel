// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/asm/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/arch/x86_64/asm/syscall.rs"]
pub mod syscall;

pub use syscall::{syscall_entry_asm, SYSCALL_FRAME_WORDS};
