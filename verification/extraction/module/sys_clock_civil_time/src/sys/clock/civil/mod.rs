// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/sys/clock/civil/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/sys/clock/civil/days.rs"]
pub mod days;

#[path = "../../../../../../../../src/sys/clock/civil/time.rs"]
pub mod time;

pub use days::{days_in_month, days_in_year, is_leap_year};
pub use time::{from_unix, to_unix, CivilTime, UNIX_EPOCH_YEAR};
