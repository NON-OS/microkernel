// NONOS Operating System (AGPL-3.0-or-later)
//! The tries of the shared bring-up, with the budget and schedule it reads
//! beside it as the library has them.

#[path = "../../libc/src/bringup/attempts.rs"]
pub mod attempts;
pub use crate::bringup_deadline as deadline;
pub use crate::bringup_schedule as schedule;
