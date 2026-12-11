// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/interrupts/safety/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/interrupts/safety/context.rs"]
pub mod context;

pub use context::{depth_of, in_interrupt_context, set_interrupt_context, InterruptContext};
