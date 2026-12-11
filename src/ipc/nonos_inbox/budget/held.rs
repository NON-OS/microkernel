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


//! One inbox bytes and messages, and taking a message into them.

use super::alloc::collections::BTreeMap;
use super::limits::*;
use super::own::Own;

/// The bytes one inbox holds, and how many bytes and messages each sender
/// has waiting in it. `total` in every call is the bytes waiting in every
/// inbox, which each call keeps in step with this inbox.
pub(crate) struct Held {
    pub(super) bytes: usize,
    /// The most messages one sender may have waiting: half the inbox.
    pub(super) slot_share: usize,
    pub(super) senders: BTreeMap<u32, Share>,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Share {
    pub(super) bytes: usize,
    pub(super) slots: usize,
    /// Of `bytes`, those charged to the sender-group allowance.
    pub(super) own: usize,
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
}
