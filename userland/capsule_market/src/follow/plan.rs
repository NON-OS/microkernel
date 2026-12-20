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
//! Following a publisher from the chain. Each local listing is asked of
//! settle LISTING, which reads the registry logs; a row it names is only a
//! hint until the view 40 row, proven against a verified head, holds the
//! same release hash and is live. Only then is the release fetched from
//! its uri (page.rs) and checked against that hash (take.rs). Pure.

use alloc::vec::Vec;

use nonos_settle_proto::{Fetch, Listed};

use super::rows::{Ask, Followed, Row};
use crate::work::{OnChain, WorkCache};

/// A listing answered is asked again this long after, in seconds.
pub const FOLLOW_EVERY: u64 = 1_800;
/// A listing whose ask failed is asked again this soon.
pub const FOLLOW_RETRY: u64 = 60;
pub const ROWS_MAX: usize = 32;
/// A row whose proof is not read this long after it joined is dropped
/// until the next LISTING names it again.
pub const ROW_WAIT: u64 = 300;
const DUE_MAX: usize = 32;

#[derive(Default)]
pub struct Plan {
    /// When each listing is next asked, in seconds.
    due: Vec<((u64, [u8; 32]), u64)>,
    /// Each row waiting, with the second it joined.
    pub(super) rows: Vec<(Row, u64)>,
    pub(super) fetching: Option<Row>,
    pub(super) got: Vec<u8>,
    /// The length the first page of the fetch gave.
    pub(super) total: usize,
}

impl Plan {
    /// A proven row to fetch, else a listing due; the proofs a row lacks
    /// are queued on `work`.
    pub fn next(&mut self, followed: &[Followed], work: &mut WorkCache, now: u64) -> Option<Ask> {
        let says: Vec<OnChain> = self
            .rows
            .iter()
            .map(|(r, _)| work.proven(r.key(), &r.listed.release_hash, now))
            .collect();
        let mut proven = None;
        let mut waiting = Vec::new();
        for ((row, at), says) in self.rows.drain(..).zip(says) {
            match says {
                OnChain::Listed if proven.is_none() => proven = Some(row),
                OnChain::Listed => waiting.push((row, at)),
                OnChain::Unread if now.saturating_sub(at) < ROW_WAIT => waiting.push((row, at)),
                OnChain::Unread | OnChain::NotListed | OnChain::NoChain => {}
            }
        }
        self.rows = waiting;
        if let Some(row) = proven {
            let (url, release_hash) = (row.listed.uri.clone(), row.listed.release_hash);
            self.got.clear();
            self.fetching = Some(row);
            return Some(Ask::Fetch(Fetch::Release { url, release_hash }));
        }
        let f = followed.iter().find(|f| self.due_at(f.chain, f.listing) <= now)?;
        self.set_due((f.chain, f.listing), now.saturating_add(FOLLOW_RETRY));
        Some(Ask::Listing(f.clone()))
    }

    /// LISTING answered for `listing`, or failed (None): its rows not held
    /// replace those it had waiting.
    pub fn on_listing(&mut self, f: &Followed, rows: Option<Vec<Listed>>, now: u64) {
        let Some(rows) = rows else { return };
        self.set_due((f.chain, f.listing), now.saturating_add(FOLLOW_EVERY));
        self.rows.retain(|(r, _)| r.chain != f.chain || r.listed.listing_id != f.listing);
        for listed in rows.into_iter().filter(|l| !f.held.contains(&l.release_id)) {
            let row = Row { id: f.id.clone(), chain: f.chain, listed };
            if self.rows.len() < ROWS_MAX && !self.rows.iter().any(|(r, _)| *r == row) {
                self.rows.push((row, now));
            }
        }
    }

    /// Whether rows wait on proofs, so the loop wakes to look again.
    pub fn waits(&self) -> bool {
        !self.rows.is_empty()
    }

    fn due_at(&self, chain: u64, listing: [u8; 32]) -> u64 {
        self.due.iter().find(|d| d.0 == (chain, listing)).map_or(0, |d| d.1)
    }

    fn set_due(&mut self, key: (u64, [u8; 32]), at: u64) {
        self.due.retain(|d| d.0 != key);
        if self.due.len() >= DUE_MAX {
            self.due.remove(0);
        }
        self.due.push((key, at));
    }
}
