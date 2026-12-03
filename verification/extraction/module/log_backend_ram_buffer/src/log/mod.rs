// NONOS Operating System (AGPL-3.0-or-later)

pub mod backend;

pub mod types;

pub use backend::{LogBackend, RamBufferBackend, RAM_BUF_SIZE};
pub use types::{LogEntry, Severity};
