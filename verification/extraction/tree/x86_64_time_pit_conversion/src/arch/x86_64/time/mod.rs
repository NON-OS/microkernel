// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/time/` this crate reaches, each included by #[path].

pub mod pit;

pub use pit::{AccessMode as PitAccessMode, Channel as PitChannel, Mode as PitMode, PitError, PitStatistics, PIT_FREQUENCY};
