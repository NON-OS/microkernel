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
//! The plan asks of settle as ASYNC LISTING and FETCH, one in flight, beside
//! the READs of the bond and work caches; one not sent fails at once.

use alloc::vec::Vec;

use nonos_libc::ipc_send;
use nonos_settle_proto::{chain_hash, request_async, OP_FETCH, OP_LISTING};

use super::{Ask, Followed, Plan};
use crate::bonds::settle;
use crate::chain_hosts::Host;
use crate::store::Store;
use crate::work::WorkCache;

/// An ask unanswered this long is dropped; a fetch waits on the network.
const LATE_MS: u64 = 60_000;
const TICK_MS: u64 = 1_000;

pub(super) struct Pending {
    pub(super) req: u32,
    pub(super) pid: u32,
    sent_ms: u64,
    /// The listing asked, for LISTING; None for FETCH.
    pub(super) listing: Option<Followed>,
}

#[derive(Default)]
pub struct Follower {
    pub(super) plan: Plan,
    next_req: u32,
    pub(super) pending: Option<Pending>,
}

impl Follower {
    pub fn wait_ms(&self) -> u64 {
        TICK_MS.saturating_mul(u64::from(self.pending.is_some() || self.plan.waits()))
    }

    /// Drops an ask past LATE_MS; asks the next when none is in flight.
    pub fn tick(&mut self, store: &Store, work: &mut WorkCache, now_ms: u64) {
        if self.pending.as_ref().is_some_and(|p| now_ms.saturating_sub(p.sent_ms) >= LATE_MS) {
            self.ended();
        }
        if self.pending.is_none() {
            let all: Vec<Followed> =
                store.local_entries().filter_map(|e| Followed::of(&Host, e)).collect();
            if let Some(ask) = self.plan.next(&all, work, now_ms / 1000) {
                self.send(ask, now_ms);
            }
        }
    }

    pub(super) fn send(&mut self, ask: Ask, now_ms: u64) {
        self.next_req = self.next_req.wrapping_add(1);
        let (body, listing) = match ask {
            Ask::Listing(f) => (
                request_async(OP_LISTING, self.next_req, &chain_hash(f.chain, &f.listing)),
                Some(f),
            ),
            Ask::Fetch(f) => {
                (f.encode().and_then(|b| request_async(OP_FETCH, self.next_req, &b)), None)
            }
        };
        let sent = match (settle(), body) {
            (Some((port, pid)), Some(tx)) if ipc_send(u64::from(port), &tx) >= 0 => Some(pid),
            _ => None,
        };
        match sent {
            Some(pid) => {
                self.pending = Some(Pending { req: self.next_req, pid, sent_ms: now_ms, listing })
            }
            None => self.ended(),
        }
    }

    /// The ask in flight, or one not sent, failed. A listing is asked again
    /// at FOLLOW_RETRY, as the plan set when it asked.
    pub(super) fn ended(&mut self) {
        self.pending = None;
        self.plan.on_page(None);
    }
}
