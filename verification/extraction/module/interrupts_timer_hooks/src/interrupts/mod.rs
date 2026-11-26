// NONOS Operating System (AGPL-3.0-or-later)

pub mod timer;

pub use timer::{clear_tick_hook, init as init_timer, set_tick_hook, TickHook};
