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
//! The work cache of the market (nox/package/contracts/spec/INSTALL-GATE.md): for
//! each (chain, work listing id) the listing as listingOf read it, the
//! meter OWNED answer, and the order that answer names as orderOf read
//! it. INSTALL_READY answers only from here; what is missing or due is
//! queued for the reads of the market. Pure.

use alloc::vec::Vec;

use nonos_marketplace_abi::{Ownership, WorkListing, WorkOrder};
use nonos_payment_proto::OwnedReply;

pub const WORK_MAX: usize = 128;
pub const WORK_QUEUE_MAX: usize = 32;
/// A chain reading this old is read again when next asked for.
pub const WORK_REFRESH_AFTER: u64 = 1_800;
/// The meter is asked again this soon after it owned nothing, so a
/// purchase just made is seen at the next recheck of the store.
pub const NOT_OWNED_RECHECK: u64 = 10;

pub type WorkKey = (u64, [u8; 32]);

/// A chain read the cache wants: a listing by its id, an order by its id.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Read {
    Listing(WorkKey),
    Order(WorkKey),
    /// `reproduced(anchor, digest)` on the release registry (rebuilt.rs).
    Rebuilt(super::rebuilt::RebuiltKey),
    /// `releaseOf(listing, release)`, proven by settle (listed.rs).
    Listed(super::listed::ListedKey),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OwnedRow {
    pub key: WorkKey,
    pub reply: Option<OwnedReply>,
    pub asked_at: u64,
}

#[derive(Default)]
pub struct WorkCache {
    pub(super) listings: Vec<(WorkKey, WorkListing)>,
    pub(super) orders: Vec<(WorkKey, WorkOrder)>,
    pub(super) owned: Vec<OwnedRow>,
    pub(super) queue: Vec<Read>,
    pub(super) owned_queue: Vec<WorkKey>,
    pub(super) rebuilt: Vec<super::rebuilt::RebuiltRow>,
    pub(super) listed: Vec<(super::listed::ListedKey, super::listed::ListedRow)>,
    /// The read in flight and when it was sent, in ms.
    pub(super) step: Option<(Read, u64)>,
}

fn due(read_at: u64, now: u64, after: u64) -> bool {
    now.saturating_sub(read_at) >= after
}

impl WorkCache {
    /// The listing, queuing a read when missing or due.
    pub fn listing(&mut self, key: WorkKey, now: u64) -> Option<WorkListing> {
        let got = self.listings.iter().find(|r| r.0 == key).map(|r| r.1);
        if got.is_none_or(|l| due(l.read_at, now, WORK_REFRESH_AFTER)) {
            self.want(Read::Listing(key));
        }
        got
    }

    /// The order, queuing a read when missing or due.
    pub fn order(&mut self, key: WorkKey, now: u64) -> Option<WorkOrder> {
        let got = self.orders.iter().find(|r| r.0 == key).map(|r| r.1);
        if got.is_none_or(|o| due(o.read_at, now, WORK_REFRESH_AFTER)) {
            self.want(Read::Order(key));
        }
        got
    }

    /// What the meter owns of the listing, and its order as the chain read
    /// it; asking the meter again when its answer is missing or due.
    pub fn ownership(&mut self, key: WorkKey, now: u64) -> Ownership {
        let row = self.owned.iter().find(|r| r.key == key).copied();
        let after = match row.and_then(|r| r.reply) {
            Some(_) => WORK_REFRESH_AFTER,
            None => NOT_OWNED_RECHECK,
        };
        if row.is_none_or(|r| due(r.asked_at, now, after)) {
            self.want_owned(key);
        }
        match row {
            None => Ownership::Unknown,
            Some(OwnedRow { reply: None, .. }) => Ownership::NotOwned,
            Some(OwnedRow { reply: Some(r), .. }) => match self.order((key.0, r.order_id), now) {
                Some(order) => Ownership::Owned { order, buyer: r.meter },
                None => Ownership::Unknown,
            },
        }
    }

    pub(super) fn want(&mut self, read: Read) {
        let busy = self.step.is_some_and(|s| s.0 == read);
        if !busy && !self.queue.contains(&read) && self.queue.len() < WORK_QUEUE_MAX {
            self.queue.push(read);
        }
    }
}
