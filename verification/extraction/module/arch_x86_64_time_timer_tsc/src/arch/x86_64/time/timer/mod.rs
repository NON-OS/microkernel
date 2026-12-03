// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../../src/arch/x86_64/time/timer/state.rs"]
pub mod state;

#[path = "../../../../../../../../../src/arch/x86_64/time/timer/tsc.rs"]
pub mod tsc;

pub use state::BOOT_TIME;
pub use tsc::{get_tsc_frequency, ns_to_tsc, rdtscp, tsc_to_ns};
