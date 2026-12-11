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

//! The bytes every inbox holds together, and whom a message is charged to.

use spin::Mutex;
use crate::ipc::nonos_channel::IpcMessage;
use crate::ipc::nonos_inbox::budget::{self, Own};

/*
 * The bytes waiting in every inbox. Taken only inside an inbox queue lock
 * (that first, then this), and the teardown of the timer, which drops inboxes,
 * runs only while no kernel lock is held (`timer_trampoline/reclaim.rs`), so
 * a plain spin lock serves.
 */
pub(super) static TOTAL: Mutex<Books> = Mutex::new(Books { bytes: 0, own: Own::new() });

/// The bytes waiting in every inbox, and how many of them each thread group
/// has waiting in inboxes its own threads own (budget.rs, NKA-2026-008).
pub(super) struct Books {
    pub(super) bytes: usize,
    pub(super) own: Own,
}

/// What every inbox together may hold now, beside the `total` they hold:
/// half this machine kernel heap at most, and never so much that the
/// heap free bytes fall under USER_MAP_FLOOR.
pub(super) fn cap_now(total: usize) -> usize {
    budget::cap_now(
        crate::memory::heap::heap_total_size(),
        crate::memory::heap::get_allocator().free_bytes(),
        crate::memory::heap::constants::USER_MAP_FLOOR,
        total,
    )
}

/// What `msg` is charged while it waits: its payload, both names, and the
/// fixed overhead.
pub(super) fn charge(msg: &IpcMessage) -> usize {
    budget::cost(msg.data.len().saturating_add(msg.from.len()).saturating_add(msg.to.len()))
}

/*
 * The sender a message is charged to: the thread group of the pid the kernel
 * stamped on it (budget.rs says why a group and not a pid), or 0 for the
 * kernel. A pid no longer in the table is charged as itself. Read
 * before the queue lock is taken, so this path never holds the process
 * table and an inbox together.
 */
pub(super) fn charged_to(msg: &IpcMessage) -> u32 {
    group_of(budget::sender_of(&msg.from))
}

/// The thread group the kernel stamped `from` with: what a round trip asks
/// of the sender of a reply (services/lifecycle/reply_from.rs).
pub(crate) fn sender_group(from: &str) -> u32 {
    group_of(budget::sender_of(from))
}

/// The thread group of `pid`, `pid` itself when it is gone, 0 for the kernel.
pub(super) fn group_of(pid: u32) -> u32 {
    match pid {
        0 => 0,
        pid => crate::process::get_process(pid).map_or(pid, |p| p.thread_group_id()),
    }
}
