// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../src/interrupts/timer/hooks.rs"]
pub mod hooks;

pub use hooks::{clear_tick_hook, init, set_tick_hook, TickHook};
