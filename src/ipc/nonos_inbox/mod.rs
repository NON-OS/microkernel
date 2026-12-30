// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Per-process IPC inboxes.
//!
//! Every inbox is registered with an explicit owner pid. Sends use
//! `try_enqueue_strict`, which fails closed when the inbox is
//! missing, when its owner pid has exited, or when the bounded queue
//! is full or out of bytes. There is no auto-registration on the IPC paths; the only
//! way to materialise an inbox is `register_inbox(name, owner_pid)`
//! (capsule-owned) or `register_or_get_bootstrap_inbox(name)`
//! (kernel-owned reply inbox, set up at spawn time).
//!
//! Capsule lifecycle integrates through `unregister_for_pid(pid)`,
//! called from `process::exit::finalize_teardown` to drop a dying capsule
//! `proc.{pid}` inbox along with everything still queued in it.

pub mod answers_name;
mod budget;
mod drop_pid;
mod enqueue;
mod enqueue_wake;
mod error;
mod inbox;
#[cfg(feature = "nonos-dev-attest")]
mod output_name;
pub mod own_names;
mod owner_of;
mod query;
mod register;
mod registry;
mod stats;
#[cfg(feature = "nonos-dev-attest")]
pub mod stuck_scan;
mod take;
mod waiter;

pub use drop_pid::{unregister_all_but_output, unregister_for_pid};
pub use enqueue::try_enqueue_strict;
pub use error::{InboxError, StrictEnqueueError};
pub(crate) use inbox::sender_group;
pub use owner_of::owner_of;
pub use query::{
    capacity, clear, exists, get_inbox_stats, is_empty, is_full, len, peek, probe,
    try_dequeue_existing,
};
pub use register::{
    register_inbox, register_inbox_with_capacity, register_or_get_bootstrap_inbox, unregister_inbox,
};
pub use registry::{DEFAULT_INBOX_CAPACITY, KERNEL_OWNER, MAX_INBOX_CAPACITY, MIN_INBOX_CAPACITY};
pub use stats::InboxStatsSnapshot;
pub use take::take_front;
pub use waiter::{unwait, wait_on, wake_waiter};
