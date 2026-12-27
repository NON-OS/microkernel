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

//! The keys of the recovery words and the pool as they see it.

use shielded_pool_core::keys::{Keys, Phrase};
use shielded_pool_core::scan::{Event, View};
use shielded_pool_core::Error;

use crate::owed::Payouts;
use crate::received::Kept;
use crate::{Pool, Stop};

/// One open wallet of the pool.
pub struct Session {
    keys: Keys,
    pub(crate) view: View,
    pub(crate) pool: Pool,
    pub(crate) deployed: u64,
    pub(crate) next: u64,
    pub(crate) paid: u64,
    pub(crate) got: Kept,
    pub(crate) paid_out: Payouts,
}

impl Session {
    /// The first account of `words` on `pool`, which was deployed in the
    /// block `deployed`: nothing read yet.
    pub fn open(words: &str, pool: Pool, deployed: u64) -> Result<Session, Stop> {
        let keys = Phrase::parse(words)
            .and_then(|phrase| phrase.seed(""))
            .and_then(|seed| Keys::from_seed(&seed, 0))
            .map_err(|_| Stop::Keys)?;
        let (view, got, paid_out) = (View::default(), Kept::default(), Payouts::default());
        Ok(Session { keys, view, pool, deployed, next: deployed, paid: 0, got, paid_out })
    }

    /// The `nox1` address payments are sent to.
    pub fn address(&self) -> Result<String, Stop> {
        self.keys.address().map(|a| a.text()).map_err(|_| Stop::Keys)
    }

    /// The next block a sync reads from.
    pub fn read_to(&self) -> u64 {
        self.next
    }

    /// The pool this session is of.
    pub fn pool(&self) -> Pool {
        self.pool
    }

    /// The payments of this account the next insert puts in the tree, and
    /// those it leaves waiting: an insert takes the oldest waiting of every
    /// wallet (shielded_pool_core::transfer::cover), not this wallet's first.
    pub fn inserts_own(&self) -> (u32, u32) {
        let cover = shielded_pool_core::transfer::cover(&self.view);
        let own = self.view.queued().iter().map(|(i, _)| cover.contains(i));
        own.fold((0, 0), |(i, l), inserted| if inserted { (i + 1, l) } else { (i, l + 1) })
    }

    /// The most units of `asset` one payment or withdrawal can move now: a
    /// transfer spends one note of a token, or one or two of ETH, already in
    /// the tree (shielded_pool_core::transfer::plan), however many it holds.
    pub fn one_payment(&self, asset: &shielded_pool_core::note::Asset) -> u128 {
        let mut values: Vec<u64> =
            self.view.unspent().filter(|o| o.note.asset == *asset).map(|o| o.note.value).collect();
        values.sort_unstable_by(|a, b| b.cmp(a));
        let notes = if shielded_pool_core::note::is_token(asset) { 1 } else { 2 };
        values.iter().take(notes).map(|v| u128::from(*v)).sum()
    }

    /// What the session holds, an asset a line, ETH first then by address.
    pub fn held(&self) -> Vec<crate::Held> {
        crate::held::of(&self.view)
    }

    /// The notes that reached this wallet, oldest first, and how many older
    /// ones are no longer kept.
    pub fn received(&self) -> (&[crate::Received], u64) {
        self.got.all()
    }

    /// The keys and the view, for a transfer to be planned and built on.
    pub fn parts(&self) -> (&Keys, &View) {
        (&self.keys, &self.view)
    }

    /// Reads one page into the view. An event the view already holds is
    /// passed over, so a page read twice changes nothing.
    pub(crate) fn read(&mut self, page: &[(u64, Event)]) -> Result<u64, Stop> {
        let mut fresh = 0u64;
        for (block, event) in page {
            let known = match event {
                Event::Paid(p) => p.index < self.paid,
                Event::Settled(s) => record_index(&s.record)? < self.view.tree().count(),
            };
            if known {
                continue;
            }
            self.view.read(&self.keys, event).map_err(|_: Error| Stop::History)?;
            self.got.read(&self.view, event, *block);
            self.paid_out.read(event);
            if let Event::Paid(p) = event {
                self.paid = p.index.saturating_add(1);
            }
            fresh = fresh.saturating_add(1);
        }
        Ok(fresh)
    }
}

/// The insert index a record names: its first four bytes.
fn record_index(record: &[u8]) -> Result<u64, Stop> {
    shielded_pool_core::record::Record::decode(record)
        .map(|r| u64::from(r.insert_index))
        .map_err(|_| Stop::History)
}

impl Session {
    /// Forgets everything read: the next sync starts at the deployment.
    pub fn forget(&mut self) {
        (self.view, self.next, self.paid) = (View::default(), self.deployed, 0);
        (self.got, self.paid_out) = (Kept::default(), Payouts::default());
    }
}
