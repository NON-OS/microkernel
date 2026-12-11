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

//! Reading inboxes by name without creating one: taking or peeking at the
//! next message, the counts and bounds, clearing, and the totals of the registry.

use alloc::{string::String, vec::Vec};
use core::sync::atomic::Ordering;

use super::registry::{GLOBAL_STATS, REGISTRY};
use super::stats::InboxStatsSnapshot;
use crate::ipc::nonos_channel::IpcMessage;

/// Dequeue without auto-registration. Returns `None` if no inbox is
/// registered under that name. The dequeuing capsule must have been
/// pre-registered (the kernel for reply inboxes, `capsule_spawn` for
/// `proc.{pid}`).
pub fn try_dequeue_existing(module: &str) -> Option<IpcMessage> {
    let reg = REGISTRY.read();
    let inbox = reg.map.get(module)?;
    super::take::next_current(inbox)
}

pub fn peek(module: &str) -> Option<IpcMessage> {
    REGISTRY.read().map.get(module).and_then(|i| i.peek())
}

pub fn len(module: &str) -> usize {
    REGISTRY.read().map.get(module).map(|i| i.len()).unwrap_or(0)
}

pub fn is_full(module: &str) -> bool {
    REGISTRY.read().map.get(module).map(|i| i.is_full()).unwrap_or(false)
}

pub fn is_empty(module: &str) -> bool {
    REGISTRY.read().map.get(module).map(|i| i.is_empty()).unwrap_or(true)
}

pub fn capacity(module: &str) -> Option<usize> {
    REGISTRY.read().map.get(module).map(|i| i.capacity())
}

pub fn exists(module: &str) -> bool {
    REGISTRY.read().map.contains_key(module)
}

pub fn get_inbox_stats(module: &str) -> Option<InboxStatsSnapshot> {
    REGISTRY.read().map.get(module).map(|i| i.get_stats())
}

pub fn clear(module: &str) -> usize {
    REGISTRY.read().map.get(module).map(|i| i.clear()).unwrap_or(0)
}

pub fn list_inboxes() -> Vec<String> {
    REGISTRY.read().map.keys().cloned().collect()
}

pub fn inbox_count() -> usize {
    REGISTRY.read().map.len()
}

pub fn get_global_stats() -> (u64, u64) {
    (
        GLOBAL_STATS.total_inboxes_created.load(Ordering::Relaxed),
        GLOBAL_STATS.total_inboxes_removed.load(Ordering::Relaxed),
    )
}
