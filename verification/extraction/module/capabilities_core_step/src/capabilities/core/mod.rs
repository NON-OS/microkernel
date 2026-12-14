// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/capabilities/core/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/capabilities/core/create.rs"]
pub mod create;

#[path = "../../../../../../../src/capabilities/core/derive.rs"]
pub mod derive;

#[path = "../../../../../../../src/capabilities/core/ipc/mod.rs"]
pub mod ipc;

#[path = "../../../../../../../src/capabilities/core/life.rs"]
pub mod life;

#[path = "../../../../../../../src/capabilities/core/links.rs"]
pub mod links;

#[path = "../../../../../../../src/capabilities/core/make.rs"]
pub mod make;

#[path = "../../../../../../../src/capabilities/core/make_steps.rs"]
pub mod make_steps;

#[path = "../../../../../../../src/capabilities/core/mask.rs"]
pub mod mask;

#[path = "../../../../../../../src/capabilities/core/member.rs"]
pub mod member;

#[path = "../../../../../../../src/capabilities/core/notice.rs"]
pub mod notice;

#[path = "../../../../../../../src/capabilities/core/objects.rs"]
pub mod objects;

#[path = "../../../../../../../src/capabilities/core/outcome.rs"]
pub mod outcome;

#[path = "../../../../../../../src/capabilities/core/quota.rs"]
pub mod quota;

#[path = "../../../../../../../src/capabilities/core/relink.rs"]
pub mod relink;

#[path = "../../../../../../../src/capabilities/core/rendezvous.rs"]
pub mod rendezvous;

#[path = "../../../../../../../src/capabilities/core/revoke.rs"]
pub mod revoke;

#[path = "../../../../../../../src/capabilities/core/slot.rs"]
pub mod slot;

#[path = "../../../../../../../src/capabilities/core/step.rs"]
pub mod step;

#[path = "../../../../../../../src/capabilities/core/sweep.rs"]
pub mod sweep;

#[path = "../../../../../../../src/capabilities/core/types.rs"]
pub mod types;

#[path = "../../../../../../../src/capabilities/core/waits.rs"]
pub mod waits;

pub use step::step;
pub use types::{Call, Cap, CapError, Handle, Pid, SlotRef, Table, KIND_ENDPOINT, KIND_NOTIFICATION, SLOTS};
