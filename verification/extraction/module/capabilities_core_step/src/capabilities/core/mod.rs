// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../src/capabilities/core/create.rs"]
pub mod create;

#[path = "../../../../../../../src/capabilities/core/derive.rs"]
pub mod derive;

pub mod ipc;

#[path = "../../../../../../../src/capabilities/core/links.rs"]
pub mod links;

#[path = "../../../../../../../src/capabilities/core/relink.rs"]
pub mod relink;

#[path = "../../../../../../../src/capabilities/core/revoke.rs"]
pub mod revoke;

#[path = "../../../../../../../src/capabilities/core/slot.rs"]
pub mod slot;

#[path = "../../../../../../../src/capabilities/core/step.rs"]
pub mod step;

#[path = "../../../../../../../src/capabilities/core/types.rs"]
pub mod types;

pub use step::step;
pub use types::{Call, Cap, CapError, Handle, Pid, SlotRef, Table, KIND_ENDPOINT, KIND_NOTIFICATION, SLOTS};
