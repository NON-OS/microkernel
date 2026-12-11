// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/interrupts/` this crate reaches, each included by #[path].

pub mod timer;

pub use timer::{clear_tick_hook, init as init_timer, set_tick_hook, TickHook};
