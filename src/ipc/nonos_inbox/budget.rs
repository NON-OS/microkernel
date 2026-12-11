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

//! How many bytes the kernel holds queued in IPC inboxes, and the rule a
//! message must pass to be held.
//!
//! An inbox counted messages only: 1024 of up to 1 MiB each is a gigabyte
//! held in a 256 MiB kernel heap, and a heap that runs out halts the
//! machine. Any capsule that could send to an inbox, its own included, could
//! do that. Now every inbox together holds at most TOTAL_BYTES_MAX, one inbox
//! at most INBOX_BYTES_MAX, and one sender at most SHARE_BYTES_MAX of any one
//! inbox bytes and half of its slots, so one sender that floods a service
//! leaves the other half of its inbox to the rest, whether it floods with
//! large messages or with many small ones. Two senders flooding together
//! can still fill an inbox between them, and the total is shared by every
//! inbox; the share bounds one sender, not a coalition. A message past any
//! of them is refused as a full queue (EAGAIN or EBUSY to the sender), which
//! a sender already meets when an inbox holds all of its messages.
//!
//! A sender is a thread group, not a pid: every thread is its own pid, and a
//! share per thread let one capsule hold the every slot of an inbox by sending
//! from enough threads (NKA-2026-007). The inbox says which group a message
//! was charged to, and gives it back to that group however long the message
//! waited.
//!
//! Two more bounds hold the total itself (NKA-2026-008):
//!
//! - every inbox together holds at most `total_cap` of the kernel heap: half
//!   of it, and never past TOTAL_BYTES_MAX. On a small machine the heap is
//!   96 MiB, and a total equal to it let IPC alone empty the heap;
//! - what a thread group has waiting in inboxes its own threads own, across
//!   all of them, is at most OWN_BYTES_MAX. The inbox of a thread serves no
//!   endpoint, so a capsule could send into a dozen of its own threads'
//!   inboxes, never read them, and hold the whole total, refusing IPC to
//!   everyone else.
//!
//! There is deliberately no cap on what one sender has waiting across every
//! inbox: replies wait in the inbox of the client that asked, so such a cap
//! would let a client that never reads its replies spend a server whole
//! allowance and cut every other client off. A flooder reaches only the
//! inboxes its peer list allows and holds at most half of each. The kernel
//! own messages (sender 0) count against the inbox and the total only.

extern crate alloc;

use alloc::collections::BTreeMap;

pub(crate) const TOTAL_BYTES_MAX: usize = 96 << 20;
pub(crate) const INBOX_BYTES_MAX: usize = 16 << 20;
pub(crate) const SHARE_BYTES_MAX: usize = INBOX_BYTES_MAX / 2;
/// What one thread group may have waiting in inboxes its own threads own,
/// across every one of them: one share of one inbox.
pub(crate) const OWN_BYTES_MAX: usize = SHARE_BYTES_MAX;

/// What every inbox together may hold on a kernel heap of `heap` bytes: half
/// the heap, and never more than TOTAL_BYTES_MAX. A heap not yet measured
/// (0) is held to TOTAL_BYTES_MAX alone.
pub(crate) fn total_cap(heap: usize) -> usize {
    if heap == 0 {
        TOTAL_BYTES_MAX
    } else {
        TOTAL_BYTES_MAX.min(heap / 2)
    }
}

/// What every inbox together may hold right now: `total_cap` of a heap of
/// `heap` bytes, and no more than leaves `floor` of its `free` bytes free.
/// `total` is what the inboxes already hold. The fixed cap alone let IPC take
/// the heap to its floor when the rest of the kernel already held most of
/// it, and the next allocation that could not fail halted the machine
/// (NKA-2026-137).
pub(crate) fn cap_now(heap: usize, free: usize, floor: usize, total: usize) -> usize {
    total_cap(heap).min(total.saturating_add(free.saturating_sub(floor)))
}

/// The bytes each thread group has waiting in inboxes its own threads own,
/// across all of them.
pub(crate) struct Own {
    groups: BTreeMap<u32, usize>,
}

impl Own {
    pub(crate) const fn new() -> Self {
        Self { groups: BTreeMap::new() }
    }

    pub(crate) fn held_by(&self, group: u32) -> usize {
        self.groups.get(&group).copied().unwrap_or(0)
    }

    fn take(&mut self, group: u32, cost: usize) {
        let held = self.held_by(group);
        let left = held.saturating_sub(cost);
        if left == 0 {
            self.groups.remove(&group);
        } else {
            self.groups.insert(group, left);
        }
    }
}

/// What a queued message holds beyond its payload and names: its envelope
/// and its place in the queue.
pub(crate) const MESSAGE_OVERHEAD: usize = 128;

/// What a message carrying `bytes` (payload and both names) is charged while
/// it waits.
pub(crate) fn cost(bytes: usize) -> usize {
    bytes.saturating_add(MESSAGE_OVERHEAD)
}

/// The pid the kernel stamped on a message as `proc.<pid>`, or 0 for a
/// message the kernel sent under a name of its own.
pub(crate) fn sender_of(from: &str) -> u32 {
    from.strip_prefix("proc.").and_then(|s| s.parse::<u32>().ok()).map_or(0, |pid| pid)
}

/// The bytes one inbox holds, and how many bytes and messages each sender
/// has waiting in it. `total` in every call is the bytes waiting in every
/// inbox, which each call keeps in step with this inbox.
pub(crate) struct Held {
    bytes: usize,
    /// The most messages one sender may have waiting: half the inbox.
    slot_share: usize,
    senders: BTreeMap<u32, Share>,
}

#[derive(Clone, Copy, Default)]
struct Share {
    bytes: usize,
    slots: usize,
    /// Of `bytes`, those charged to the sender-group allowance.
    own: usize,
}

impl Held {
    /// The books of an inbox that holds at most `capacity` messages.
    pub(crate) const fn new(capacity: usize) -> Self {
        Self { bytes: 0, slot_share: capacity / 2, senders: BTreeMap::new() }
    }

    // The host proofs' view (kernel_proofs inbox_budget); the kernel uses
    // the *_with forms, which carry the heap cap and the own-group books.
    #[cfg(test)]
    /// Take a message costing `cost` from `sender`, or refuse it and change
    /// nothing, with every inbox together held to TOTAL_BYTES_MAX.
    pub(crate) fn admit(&mut self, total: &mut usize, sender: u32, cost: usize) -> bool {
        self.admit_with(total, TOTAL_BYTES_MAX, &mut Own::new(), sender, false, cost)
    }

    /// Take a message costing `cost` from `sender`, or refuse it and change
    /// nothing. Every inbox together is held to `cap`, and when `own` is set
    /// (the group of the sender owns this inbox) the group is held to
    /// OWN_BYTES_MAX across all of its own inboxes.
    pub(crate) fn admit_with(
        &mut self,
        total: &mut usize,
        cap: usize,
        groups: &mut Own,
        sender: u32,
        own: bool,
        cost: usize,
    ) -> bool {
        let fits = |held: usize, max: usize| held.checked_add(cost).is_some_and(|n| n <= max);
        let share = self.share_of(sender);
        if !fits(*total, cap) || !fits(self.bytes, INBOX_BYTES_MAX) {
            return false;
        }
        let own = own && sender != 0;
        if sender != 0 && (!fits(share.bytes, SHARE_BYTES_MAX) || share.slots >= self.slot_share) {
            return false;
        }
        if own && !fits(groups.held_by(sender), OWN_BYTES_MAX) {
            return false;
        }
        *total += cost;
        self.bytes += cost;
        if sender != 0 {
            let own_cost = if own { cost } else { 0 };
            self.senders.insert(
                sender,
                Share {
                    bytes: share.bytes + cost,
                    slots: share.slots + 1,
                    own: share.own + own_cost,
                },
            );
            if own {
                groups.groups.insert(sender, groups.held_by(sender) + cost);
            }
        }
        true
    }

    // The host proofs' view (kernel_proofs inbox_budget); the kernel uses
    // the *_with forms, which carry the heap cap and the own-group books.
    #[cfg(test)]
    /// A message from `sender` costing `cost` left this inbox.
    pub(crate) fn release(&mut self, total: &mut usize, sender: u32, cost: usize) {
        self.release_with(total, &mut Own::new(), sender, false, cost)
    }

    /// A message from `sender` costing `cost`, charged to its group
    /// allowance when `own`, left this inbox.
    pub(crate) fn release_with(
        &mut self,
        total: &mut usize,
        groups: &mut Own,
        sender: u32,
        own: bool,
        cost: usize,
    ) {
        let cost = cost.min(self.bytes);
        *total = total.saturating_sub(cost);
        self.bytes -= cost;
        if let Some(share) = self.senders.get_mut(&sender) {
            share.bytes = share.bytes.saturating_sub(cost);
            share.slots = share.slots.saturating_sub(1);
            if own {
                share.own = share.own.saturating_sub(cost);
                groups.take(sender, cost);
            }
            if share.slots == 0 {
                self.senders.remove(&sender);
            }
        }
    }

    // The host proofs' view (kernel_proofs inbox_budget); the kernel uses
    // the *_with forms, which carry the heap cap and the own-group books.
    #[cfg(test)]
    /// Every message left at once: the inbox was cleared or dropped.
    pub(crate) fn release_all(&mut self, total: &mut usize) {
        self.release_all_with(total, &mut Own::new())
    }

    /// Every message left at once, and the allowance of each group gets back
    /// what it had waiting here.
    pub(crate) fn release_all_with(&mut self, total: &mut usize, groups: &mut Own) {
        *total = total.saturating_sub(self.bytes);
        self.bytes = 0;
        for (sender, share) in &self.senders {
            groups.take(*sender, share.own);
        }
        self.senders.clear();
    }

    pub(crate) fn bytes(&self) -> usize {
        self.bytes
    }

    // The host proofs' view (kernel_proofs inbox_budget); the kernel uses
    // the *_with forms, which carry the heap cap and the own-group books.
    #[cfg(test)]
    pub(crate) fn held_by(&self, sender: u32) -> usize {
        self.share_of(sender).bytes
    }

    // The host proofs' view (kernel_proofs inbox_budget); the kernel uses
    // the *_with forms, which carry the heap cap and the own-group books.
    #[cfg(test)]
    /// How many messages `sender` has waiting here.
    pub(crate) fn slots_of(&self, sender: u32) -> usize {
        self.share_of(sender).slots
    }

    fn share_of(&self, sender: u32) -> Share {
        self.senders.get(&sender).copied().unwrap_or_default()
    }
}
