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

//! Per-module message inbox.

extern crate alloc;

use alloc::collections::VecDeque;
use core::sync::atomic::Ordering;
use spin::Mutex;

use super::budget::{self, Held, Own};
use super::stats::{InboxStats, InboxStatsSnapshot};
use crate::ipc::nonos_channel::IpcMessage;

/*
 * The bytes waiting in every inbox. Taken only inside an inbox queue lock
 * (that first, then this), and the teardown of the timer, which drops inboxes,
 * runs only while no kernel lock is held (`timer_trampoline/reclaim.rs`), so
 * a plain spin lock serves.
 */
static TOTAL: Mutex<Books> = Mutex::new(Books { bytes: 0, own: Own::new() });

/// The bytes waiting in every inbox, and how many of them each thread group
/// has waiting in inboxes its own threads own (budget.rs, NKA-2026-008).
struct Books {
    bytes: usize,
    own: Own,
}

/// What every inbox together may hold now, beside the `total` they hold:
/// half this machine kernel heap at most, and never so much that the
/// heap free bytes fall under USER_MAP_FLOOR.
fn cap_now(total: usize) -> usize {
    budget::cap_now(
        crate::memory::heap::heap_total_size(),
        crate::memory::heap::get_allocator().free_bytes(),
        crate::memory::heap::constants::USER_MAP_FLOOR,
        total,
    )
}

/// What `msg` is charged while it waits: its payload, both names, and the
/// fixed overhead.
fn charge(msg: &IpcMessage) -> usize {
    budget::cost(msg.data.len().saturating_add(msg.from.len()).saturating_add(msg.to.len()))
}

/// The queued messages, each with the sender it was charged to and whether
/// to the allowance of that group, and what they are charged, under one lock
/// so the two never disagree.
struct Queue {
    msgs: VecDeque<(IpcMessage, u32, bool)>,
    held: Held,
}

/*
 * The sender a message is charged to: the thread group of the pid the kernel
 * stamped on it (budget.rs says why a group and not a pid), or 0 for the
 * kernel. A pid no longer in the table is charged as itself. Read
 * before the queue lock is taken, so this path never holds the process
 * table and an inbox together.
 */
fn charged_to(msg: &IpcMessage) -> u32 {
    group_of(budget::sender_of(&msg.from))
}

/// The thread group the kernel stamped `from` with: what a round trip asks
/// of the sender of a reply (services/lifecycle/reply_from.rs).
pub(crate) fn sender_group(from: &str) -> u32 {
    group_of(budget::sender_of(from))
}

/// The thread group of `pid`, `pid` itself when it is gone, 0 for the kernel.
fn group_of(pid: u32) -> u32 {
    match pid {
        0 => 0,
        pid => crate::process::get_process(pid).map_or(pid, |p| p.thread_group_id()),
    }
}

/// Per-module message inbox with bounded capacity. `owner` is the
/// pid that registered the inbox; `0` is kernel-owned (the reply
/// inboxes that capsule_spawn pre-registers). A non-zero owner is
/// liveness-checked on every strict enqueue so the kernel cannot
/// route a message to a queue whose draining capsule has exited.
pub(super) struct Inbox {
    queue: Mutex<Queue>,
    capacity: usize,
    owner: u32,
    stats: InboxStats,
}

impl Inbox {
    pub(super) fn new(capacity: usize, owner: u32) -> Self {
        let queue = Queue { msgs: VecDeque::with_capacity(capacity), held: Held::new(capacity) };
        Self { queue: Mutex::new(queue), capacity, owner, stats: InboxStats::new() }
    }

    #[inline]
    pub(super) fn owner(&self) -> u32 {
        self.owner
    }

    /// Check if inbox is full
    #[inline]
    pub(super) fn is_full(&self) -> bool {
        self.queue.lock().msgs.len() >= self.capacity
    }

    /// Check if inbox is empty
    #[inline]
    pub(super) fn is_empty(&self) -> bool {
        self.queue.lock().msgs.is_empty()
    }

    /// Get current queue length
    #[inline]
    pub(super) fn len(&self) -> usize {
        self.queue.lock().msgs.len()
    }

    /// Get inbox capacity
    #[inline]
    pub(super) fn capacity(&self) -> usize {
        self.capacity
    }

    /// Try to enqueue without blocking. Refused when the inbox holds
    /// `capacity` messages or the message does not fit the byte budget.
    pub(super) fn try_enqueue(&self, msg: IpcMessage) -> Result<(), IpcMessage> {
        let sender = charged_to(&msg);
        // A message into an inbox the group of the sender owns: a thread
        // inbox, or the service inbox of the group.
        let own = sender != 0 && sender == group_of(self.owner);
        let mut q = self.queue.lock();
        let admitted = q.msgs.len() < self.capacity && {
            let mut books = TOTAL.lock();
            let Books { bytes, own: groups } = &mut *books;
            let cap = cap_now(*bytes);
            q.held.admit_with(bytes, cap, groups, sender, own, charge(&msg))
        };
        if admitted {
            q.msgs.push_back((msg, sender, own));
            let size = q.msgs.len();
            drop(q);
            self.stats.record_enqueue(size);
            Ok(())
        } else {
            self.stats.record_dropped();
            Err(msg)
        }
    }

    /// Dequeue next message
    #[inline]
    pub(super) fn dequeue(&self) -> Option<IpcMessage> {
        let mut q = self.queue.lock();
        let (msg, sender, own) = q.msgs.pop_front()?;
        let mut books = TOTAL.lock();
        let Books { bytes, own: groups } = &mut *books;
        q.held.release_with(bytes, groups, sender, own, charge(&msg));
        drop(books);
        drop(q);
        self.stats.record_dequeue();
        Some(msg)
    }

    /// Peek at next message without removing
    pub(super) fn peek(&self) -> Option<IpcMessage> {
        self.queue.lock().msgs.front().map(|(msg, _, _)| msg.clone())
    }

    /// Get statistics snapshot
    pub(super) fn get_stats(&self) -> InboxStatsSnapshot {
        InboxStatsSnapshot {
            enqueued: self.stats.enqueued.load(Ordering::Relaxed),
            dequeued: self.stats.dequeued.load(Ordering::Relaxed),
            dropped_full: self.stats.dropped_full.load(Ordering::Relaxed),
            timeouts: self.stats.timeouts.load(Ordering::Relaxed),
            peak_size: self.stats.peak_size.load(Ordering::Relaxed),
            current_size: self.len(),
            bytes: self.queue.lock().held.bytes(),
            capacity: self.capacity,
        }
    }

    /// Clear all messages from inbox
    pub(super) fn clear(&self) -> usize {
        let mut q = self.queue.lock();
        let count = q.msgs.len();
        q.msgs.clear();
        let mut books = TOTAL.lock();
        let Books { bytes, own: groups } = &mut *books;
        q.held.release_all_with(bytes, groups);
        count
    }
}

/// An inbox unregistered or replaced with messages still queued gives their
/// bytes back to the total.
impl Drop for Inbox {
    fn drop(&mut self) {
        let mut books = TOTAL.lock();
        let Books { bytes, own: groups } = &mut *books;
        self.queue.get_mut().held.release_all_with(bytes, groups);
    }
}
