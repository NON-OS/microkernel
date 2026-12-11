// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/arch/x86_64/time/` this crate reaches, each included by #[path].

pub mod timer;

pub use timer::{get_tsc_frequency, ns_to_tsc, tsc_to_ns};
