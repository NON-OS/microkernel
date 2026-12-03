// NONOS Operating System (AGPL-3.0-or-later)

pub mod idt;

pub mod interrupt;

pub use idt::{are_enabled, disable, enable, without_interrupts};
