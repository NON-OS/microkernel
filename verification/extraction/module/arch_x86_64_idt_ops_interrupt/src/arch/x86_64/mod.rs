// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/` this crate reaches, each included by #[path].

pub mod idt;

pub mod interrupt;

pub use idt::{are_enabled, disable, enable, without_interrupts};
