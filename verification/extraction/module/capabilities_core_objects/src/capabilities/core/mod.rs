// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/capabilities/core/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/capabilities/core/ipc/mod.rs"]
pub mod ipc;

#[path = "../../../../../../../src/capabilities/core/links.rs"]
pub mod links;

#[path = "../../../../../../../src/capabilities/core/objects.rs"]
pub mod objects;

#[path = "../../../../../../../src/capabilities/core/quota.rs"]
pub mod quota;

#[path = "../../../../../../../src/capabilities/core/revoke.rs"]
pub mod revoke;

#[path = "../../../../../../../src/capabilities/core/slot.rs"]
pub mod slot;

#[path = "../../../../../../../src/capabilities/core/sweep.rs"]
pub mod sweep;

#[path = "../../../../../../../src/capabilities/core/types.rs"]
pub mod types;

pub use types::{Call, Cap, CapError, Handle, Pid, SlotRef, Table, KIND_ENDPOINT, KIND_NOTIFICATION, SLOTS};
