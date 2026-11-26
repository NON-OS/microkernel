// NONOS Operating System (AGPL-3.0-or-later)

pub mod safety;

pub use safety::{in_interrupt_context, set_interrupt_context, InterruptContext};
