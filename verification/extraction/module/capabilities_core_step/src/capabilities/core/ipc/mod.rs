// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/capabilities/core/ipc/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/capabilities/core/ipc/meet.rs"]
pub mod meet;

#[path = "../../../../../../../../src/capabilities/core/ipc/notify.rs"]
pub mod notify;

#[path = "../../../../../../../../src/capabilities/core/ipc/reply.rs"]
pub mod reply;

#[path = "../../../../../../../../src/capabilities/core/ipc/rule.rs"]
pub mod rule;

#[path = "../../../../../../../../src/capabilities/core/ipc/transfer.rs"]
pub mod transfer;

#[path = "../../../../../../../../src/capabilities/core/ipc/types.rs"]
pub mod types;

pub use notify::{signal, wait, Notes, RIGHT_SIGNAL, RIGHT_WAIT};
pub use reply::reply;
pub use transfer::transfer;
pub use rule::{receive, send};
pub use types::{ix, Delivered, Ipc, IpcError, Msg, Queue, Received, Sent, TState, MSG_WORDS, NO_TABLE, OBJ_INDEX_BITS, RIGHT_GRANT, RIGHT_RECV, RIGHT_SEND};
