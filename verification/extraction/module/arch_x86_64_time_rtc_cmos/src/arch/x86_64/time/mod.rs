// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/time/` this crate reaches, each included by #[path].

pub mod rtc;

pub use rtc::{PeriodicRate as RtcPeriodicRate, Register as RtcRegister, RtcAlarm, RtcError, RtcStatistics, RtcTime};
