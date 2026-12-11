// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/time/rtc/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../../src/arch/x86_64/time/rtc/types/time.rs"]
pub mod time;

pub use time::RtcTime;
