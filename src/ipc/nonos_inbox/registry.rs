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

//! Global inbox registry.
//!
//! Production routing rule: every inbox has an owner pid, recorded
//! at registration. `try_enqueue_strict` fails with `MissingInbox`
//! if no row exists, with `DeadOwner` if the pid of the inbox has fallen
//! out of `PROCESS_TABLE`, and with `QueueFull` if the bounded
//! queue is full or the message does not fit the byte budget
//! (`budget.rs`). There is no auto-registration on the send/recv
//! paths. The only path that creates an inbox without an explicit
//! pid is `register_or_get_bootstrap_inbox`, used by `capsule_spawn`
//! to set up the reply inboxes of the kernel (owner = 0 = kernel).

extern crate alloc;

use alloc::{collections::BTreeMap, string::String, sync::Arc};
use core::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use spin::RwLock;

use super::inbox::Inbox;

pub const DEFAULT_INBOX_CAPACITY: usize = 1024;
pub const MIN_INBOX_CAPACITY: usize = 16;
pub const MAX_INBOX_CAPACITY: usize = 65536;

/// `0` marks an inbox owned by the kernel rather than a capsule.
/// Used for reply inboxes the spawn pipeline pre-registers; never
/// liveness-checked.
pub const KERNEL_OWNER: u32 = 0;

pub(super) struct Registry {
    pub(super) map: BTreeMap<String, Arc<Inbox>>,
}

impl Registry {
    const fn new() -> Self {
        Self { map: BTreeMap::new() }
    }
}

pub(super) static REGISTRY: RwLock<Registry> = RwLock::new(Registry::new());
pub(super) static DEFAULT_CAP: AtomicUsize = AtomicUsize::new(DEFAULT_INBOX_CAPACITY);
pub(super) static GLOBAL_STATS: GlobalStats = GlobalStats::new();

pub(super) struct GlobalStats {
    pub(super) total_inboxes_created: AtomicU64,
    pub(super) total_inboxes_removed: AtomicU64,
}

impl GlobalStats {
    const fn new() -> Self {
        Self { total_inboxes_created: AtomicU64::new(0), total_inboxes_removed: AtomicU64::new(0) }
    }
}

pub fn set_default_capacity(cap: usize) {
    let clamped = cap.clamp(MIN_INBOX_CAPACITY, MAX_INBOX_CAPACITY);
    DEFAULT_CAP.store(clamped, Ordering::Relaxed);
}

pub fn get_default_capacity() -> usize {
    DEFAULT_CAP.load(Ordering::Relaxed)
}
