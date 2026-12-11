// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/idt/` this crate reaches, each included by #[path].

pub mod ops;

pub use ops::{are_enabled, disable, enable};
pub use ops::{without_interrupts};
