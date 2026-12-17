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
//! The chain of the work cache reads, one at a time: READ 80 (listingOf) for a
//! listing, READ 82 (orderOf) for an order, READ 90 and 91 for a release
//! (rebuilt_read.rs), READ 40 for a registry row (listed.rs), as ASYNC
//! steps through settle,
//! sharing the one read of the bond cache in flight. Pure.

use alloc::vec::Vec;

use nonos_marketplace_abi::{WorkListing, WorkOrder};

use super::cache::{Read, WorkCache, WORK_MAX};
use crate::bonds::{Ask, STEP_MS};

pub const VIEW_LISTING: u16 = 80;
pub const VIEW_ORDER: u16 = 82;

/// Keep `row` in place of those of its key, the oldest reading leaving when full.
pub(super) fn put<K: PartialEq, T>(
    rows: &mut Vec<(K, T)>,
    key: K,
    row: T,
    read_at: impl Fn(&T) -> u64,
) {
    rows.retain(|r| r.0 != key);
    if rows.len() >= WORK_MAX {
        if let Some((i, _)) = rows.iter().enumerate().min_by_key(|(_, r)| read_at(&r.1)) {
            rows.remove(i);
        }
    }
    rows.push((key, row));
}

impl WorkCache {
    /// The read of the queue head, when nothing is in flight.
    pub fn next(&mut self, now_ms: u64) -> Option<Ask> {
        if self.step.is_some() || self.queue.is_empty() {
            return None;
        }
        let read = self.queue.remove(0);
        self.step = Some((read, now_ms));
        let (chain, view, args) = match read {
            Read::Listing((chain, id)) => (chain, VIEW_LISTING, Vec::from([id])),
            Read::Order((chain, id)) => (chain, VIEW_ORDER, Vec::from([id])),
            Read::Rebuilt(k) => {
                let (view, args) = k.ask();
                (k.chain, view, args)
            }
            Read::Listed(k) => {
                let (view, args) = k.ask();
                (k.chain, view, args)
            }
        };
        Some(Ask { chain, view, args })
    }

    /// The read in flight answered with words, or failed (None); the next.
    pub fn on_answer(&mut self, words: Option<Vec<[u8; 32]>>, now_ms: u64) -> Option<Ask> {
        let (read, _) = self.step.take()?;
        let now = now_ms / 1000;
        match (read, words) {
            (Read::Listing(k), Some(w)) => {
                if let Some(l) = WorkListing::from_words(&w, now) {
                    put(&mut self.listings, k, l, |l| l.read_at);
                }
            }
            (Read::Order(k), Some(w)) => {
                if let Some(o) = WorkOrder::from_words(&w, now) {
                    put(&mut self.orders, k, o, |o| o.read_at);
                }
            }
            (Read::Rebuilt(k), Some(w)) => self.put_rebuilt(k, &w, now),
            (Read::Listed(k), Some(w)) => self.put_listed(k, &w, now),
            (_, None) => {}
        }
        self.next(now_ms)
    }

    /// Drop a read unanswered for STEP_MS; the next ask, if one was dropped.
    pub fn tick(&mut self, now_ms: u64) -> Option<Ask> {
        let late = self.step.is_some_and(|s| now_ms.saturating_sub(s.1) >= STEP_MS);
        late.then(|| self.step = None).and_then(|_| self.next(now_ms))
    }

    pub fn waiting(&self) -> bool {
        self.step.is_some()
    }
}
