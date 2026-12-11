// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/interrupts/idt/` this crate reaches, each included by #[path].
// The real vector classification from src/interrupts/idt.
#[path = "../../../../../src/interrupts/idt/vectors.rs"]
pub mod vectors;
