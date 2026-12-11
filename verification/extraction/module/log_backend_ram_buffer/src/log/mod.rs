// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/log/` this crate reaches, each included by #[path].

pub mod backend;

pub mod types;

pub use backend::{LogBackend, RamBufferBackend, RAM_BUF_SIZE};
pub use types::{LogEntry, Severity};
