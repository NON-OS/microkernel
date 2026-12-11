// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/interrupts/handlers/irq/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/interrupts/handlers/irq/syscall.rs"]
pub mod syscall;

pub use syscall::handle as syscall;
