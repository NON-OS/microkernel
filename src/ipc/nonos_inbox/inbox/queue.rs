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

//! An inbox, its queue and what it says of itself.

use super::alloc::collections::VecDeque;
use super::books::{Books, TOTAL};
use crate::ipc::nonos_channel::IpcMessage;
use crate::ipc::nonos_inbox::budget::Held;
use crate::ipc::nonos_inbox::stats::InboxStats;
use spin::Mutex;

/// The queued messages, each with the sender it was charged to and whether
/// to the allowance of that group, and what they are charged, under one lock
/// so the two never disagree.
pub(super) struct Queue {
    pub(super) msgs: VecDeque<(IpcMessage, u32, bool)>,
    pub(super) held: Held,
}

/// Per-module message inbox with bounded capacity. `owner` is the
/// pid that registered the inbox; `0` is kernel-owned (the reply
/// inboxes that capsule_spawn pre-registers). A non-zero owner is
/// liveness-checked on every strict enqueue so the kernel cannot
/// route a message to a queue whose draining capsule has exited.
pub(in crate::ipc::nonos_inbox) struct Inbox {
    pub(super) queue: Mutex<Queue>,
    pub(super) capacity: usize,
    pub(super) owner: u32,
    pub(super) stats: InboxStats,
}

impl Inbox {
    pub(in crate::ipc::nonos_inbox) fn new(capacity: usize, owner: u32) -> Self {
        let queue = Queue { msgs: VecDeque::with_capacity(capacity), held: Held::new(capacity) };
        Self { queue: Mutex::new(queue), capacity, owner, stats: InboxStats::new() }
    }

    #[inline]
    pub(in crate::ipc::nonos_inbox) fn owner(&self) -> u32 {
        self.owner
    }

    /// When the oldest queued message came (ms) and how many wait, unless
    /// the queue is busy now or empty. Only tried: for a timer's look.
    #[cfg(feature = "nonos-dev-attest")]
    pub(in crate::ipc::nonos_inbox) fn try_oldest(&self) -> Option<(u64, usize)> {
        let q = self.queue.try_lock()?;
        q.msgs.front().map(|(msg, _, _)| (msg.timestamp_ms, q.msgs.len()))
    }

    /// Check if inbox is full
    #[inline]
    pub(in crate::ipc::nonos_inbox) fn is_full(&self) -> bool {
        self.queue.lock().msgs.len() >= self.capacity
    }

    /// Check if inbox is empty
    #[inline]
    pub(in crate::ipc::nonos_inbox) fn is_empty(&self) -> bool {
        self.queue.lock().msgs.is_empty()
    }

    /// Get current queue length
    #[inline]
    pub(in crate::ipc::nonos_inbox) fn len(&self) -> usize {
        self.queue.lock().msgs.len()
    }

    /// Get inbox capacity
    #[inline]
    pub(in crate::ipc::nonos_inbox) fn capacity(&self) -> usize {
        self.capacity
    }

    /// The messages queued, when the oldest was queued, and whether one of
    /// `correlation` (not 0) is among them: read under the queue lock alone.
    pub(in crate::ipc::nonos_inbox) fn probe(
        &self,
        correlation: u64,
    ) -> (usize, Option<u64>, bool) {
        let q = self.queue.lock();
        let oldest = q.msgs.front().map(|(m, _, _)| m.timestamp_ms);
        let holds = correlation != 0 && q.msgs.iter().any(|(m, _, _)| m.correlation == correlation);
        (q.msgs.len(), oldest, holds)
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
