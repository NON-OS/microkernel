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

//! Messages into and out of an inbox, charged and given back.

use super::books::{cap_now, charge, charged_to, group_of, Books, TOTAL};
use super::queue::Inbox;
use crate::ipc::nonos_channel::IpcMessage;
use crate::ipc::nonos_inbox::stats::InboxStatsSnapshot;
use core::sync::atomic::Ordering;

impl Inbox {
    /// Try to enqueue without blocking. Refused when the inbox holds
    /// `capacity` messages or the message does not fit the byte budget.
    pub(in crate::ipc::nonos_inbox) fn try_enqueue(
        &self,
        msg: IpcMessage,
    ) -> Result<(), IpcMessage> {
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
    pub(in crate::ipc::nonos_inbox) fn dequeue(&self) -> Option<IpcMessage> {
        let mut q = self.queue.lock();
        let (msg, sender, own) = q.msgs.pop_front()?;
        let mut books = TOTAL.lock();
        let Books { bytes, own: groups } = &mut *books;
        q.held.release_with(bytes, groups, sender, own, charge(&msg));
        drop(books);
        drop(q);
        self.stats.record_dequeue();
        #[cfg(feature = "nonos-dev-attest")]
        if crate::ipc::nonos_inbox::answers_name::is_answers(&msg.to) {
            return Some(msg);
        }
        #[cfg(feature = "nonos-dev-attest")]
        crate::process::stuck::drained(self.owner);
        Some(msg)
    }

    /// Peek at next message without removing
    pub(in crate::ipc::nonos_inbox) fn peek(&self) -> Option<IpcMessage> {
        self.queue.lock().msgs.front().map(|(msg, _, _)| msg.clone())
    }

    /// Get statistics snapshot
    pub(in crate::ipc::nonos_inbox) fn get_stats(&self) -> InboxStatsSnapshot {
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
    pub(in crate::ipc::nonos_inbox) fn clear(&self) -> usize {
        let mut q = self.queue.lock();
        let count = q.msgs.len();
        q.msgs.clear();
        let mut books = TOTAL.lock();
        let Books { bytes, own: groups } = &mut *books;
        q.held.release_all_with(bytes, groups);
        count
    }
}
