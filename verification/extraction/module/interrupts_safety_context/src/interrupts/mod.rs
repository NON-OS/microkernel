// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/interrupts/` this crate reaches, each included by #[path].

pub mod safety;

pub use safety::{in_interrupt_context, set_interrupt_context, InterruptContext};
