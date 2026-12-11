// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/idt/ops/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/idt/ops/interrupt.rs"]
pub mod interrupt;

pub use interrupt::{are_enabled, disable, enable, without_interrupts};
