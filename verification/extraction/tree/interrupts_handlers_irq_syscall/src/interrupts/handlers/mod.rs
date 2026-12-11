// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/interrupts/handlers/` this crate reaches, each included by #[path].

pub mod irq;

pub use irq::{syscall};
