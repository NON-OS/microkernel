// NONOS Operating System (AGPL-3.0-or-later)
//! The endpoint IPC files `transfer` needs, each included from the kernel by #[path].

#[path = "../../../../../../../../src/capabilities/core/ipc/meet.rs"]
mod meet;

#[path = "../../../../../../../../src/capabilities/core/ipc/rule.rs"]
mod rule;

#[path = "../../../../../../../../src/capabilities/core/ipc/transfer.rs"]
mod transfer;

#[path = "../../../../../../../../src/capabilities/core/ipc/types.rs"]
mod types;

pub use rule::{receive, send};
pub use transfer::transfer;
pub use types::{Ipc, IpcError, TState};
