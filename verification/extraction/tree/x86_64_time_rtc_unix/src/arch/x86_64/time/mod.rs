// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/time/` this crate reaches, each included by #[path].

pub mod rtc;

pub use rtc::{Register as RtcRegister, RtcError, RtcTime};
