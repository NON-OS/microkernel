// NONOS Operating System (AGPL-3.0-or-later)

pub mod rtc;

pub use rtc::{PeriodicRate as RtcPeriodicRate, Register as RtcRegister, RtcAlarm, RtcError, RtcStatistics, RtcTime};
