// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/process/` this crate reaches, each included by #[path].

pub mod core;

pub use core::argv_bound::ARGV_BYTES_MAX;
