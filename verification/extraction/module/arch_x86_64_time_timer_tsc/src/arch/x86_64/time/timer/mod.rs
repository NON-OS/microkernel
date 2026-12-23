// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/time/timer/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/arch/x86_64/time/timer/rate.rs"]
pub mod rate;

#[path = "../../../../../../../../../src/arch/x86_64/time/timer/state.rs"]
pub mod state;

#[path = "../../../../../../../../../src/arch/x86_64/time/timer/tsc.rs"]
pub mod tsc;

pub use state::BOOT_TIME;
pub use tsc::{get_tsc_frequency, ns_to_tsc, rdtscp, tsc_rate, tsc_to_ns};
