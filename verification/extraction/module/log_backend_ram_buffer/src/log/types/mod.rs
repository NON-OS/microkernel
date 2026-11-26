// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../src/log/types/entry.rs"]
pub mod entry;

#[path = "../../../../../../../src/log/types/severity.rs"]
pub mod severity;

pub use entry::LogEntry;
pub use severity::Severity;
