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


//! Giving a message bytes back, and what an inbox holds for whom.

use super::held::{Held, Share};
use super::own::Own;

impl Held {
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

    pub(super) fn share_of(&self, sender: u32) -> Share {
        self.senders.get(&sender).copied().unwrap_or_default()
    }
}
