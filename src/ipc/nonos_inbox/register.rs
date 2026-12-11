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

//! Creating and removing named inboxes: one an owner pid registers, at the
//! default or a given capacity; the reply inboxes of the kernel, made once at
//! spawn; and removal, which drops whatever was queued.

use alloc::sync::Arc;

use super::error::InboxError;
use super::inbox::Inbox;
use super::registry::{
    DEFAULT_INBOX_CAPACITY, KERNEL_OWNER, MAX_INBOX_CAPACITY, MIN_INBOX_CAPACITY, REGISTRY,
};

/// Register an inbox owned by `owner_pid`. Errors if the name is
/// empty or already registered. The default capacity applies; use
/// [`register_inbox_with_capacity`] for a custom bound.
pub fn register_inbox(module: &str, owner_pid: u32) -> Result<(), InboxError> {
    register_inbox_with_capacity(module, owner_pid, DEFAULT_INBOX_CAPACITY)
}

/// Register an inbox with an explicit capacity and owner pid.
pub fn register_inbox_with_capacity(
    module: &str,
    owner_pid: u32,
    capacity: usize,
) -> Result<(), InboxError> {
    if module.is_empty() {
        return Err(InboxError::EmptyModuleName);
    }
    if !(MIN_INBOX_CAPACITY..=MAX_INBOX_CAPACITY).contains(&capacity) {
        return Err(InboxError::InvalidCapacity {
            value: capacity,
            min: MIN_INBOX_CAPACITY,
            max: MAX_INBOX_CAPACITY,
        });
    }
    let mut reg = REGISTRY.write();
    if reg.map.contains_key(module) {
        return Err(InboxError::AlreadyRegistered { module: module.into() });
    }
    reg.map.insert(module.into(), Arc::new(Inbox::new(capacity, owner_pid)));
    Ok(())
}

/// Bootstrap-only: idempotently ensure a kernel-owned inbox exists.
/// Used by the spawn pipeline to register reply inboxes the kernel
/// itself will drain. Owner is `KERNEL_OWNER`; never liveness-checked.
/// Must NOT be called from normal IPC send/recv paths.
pub fn register_or_get_bootstrap_inbox(module: &str) {
    if module.is_empty() {
        return;
    }
    let mut reg = REGISTRY.write();
    if !reg.map.contains_key(module) {
        let cap = DEFAULT_INBOX_CAPACITY;
        reg.map.insert(module.into(), Arc::new(Inbox::new(cap, KERNEL_OWNER)));
    }
}

/// Unregister by name, dropping all queued messages. Returns the
/// dropped count, or `None` if the inbox was not registered.
pub fn unregister_inbox(module: &str) -> Option<usize> {
    let mut reg = REGISTRY.write();
    if let Some(inbox) = reg.map.remove(module) {
        Some(inbox.len())
    } else {
        None
    }
}
