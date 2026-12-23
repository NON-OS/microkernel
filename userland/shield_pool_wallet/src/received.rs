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

//! What reached a session, note by note, as its reads found it: the asset,
//! the units, the block that put it in the tree and how it came. No memo is
//! kept, no key, and nothing of a note that is not this wallet's.

use shielded_pool_core::note::Asset;
use shielded_pool_core::scan::{Event, View};
use shielded_pool_core::tree::LEAVES;

/// The most a session keeps, the newest: older ones are counted, not kept.
pub const RECEIVED_MAX: usize = 64;

/// The leaves of a transfer that queued payments take, and the one the
/// payment of the transfer itself takes; those after it are change.
const QUEUED: u64 = 4;

/// One note that reached this wallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Received {
    pub asset: Asset,
    pub units: u64,
    /// The block of the transfer that put it in the tree.
    pub block: u64,
    /// Paid to the pool in public, not by a private payment.
    pub public: bool,
    /// Its leaf, which no other note has.
    pub leaf: u64,
}

/// The notes kept, oldest first, and how many older ones were dropped.
#[derive(Debug, Default)]
pub(crate) struct Kept {
    notes: Vec<Received>,
    dropped: u64,
}

impl Kept {
    /// Notes what the transfer just read, `event` in `block`, brought: the
    /// notes in its leaves that are this wallet's, but for its own change
    /// and what it paid itself.
    pub(crate) fn read(&mut self, view: &View, event: &Event, block: u64) {
        let Event::Settled(_) = event else { return };
        let Some(at) = view.tree().count().checked_sub(1) else { return };
        let own = view.sent().last().is_some_and(|s| u64::from(s.index) == at);
        for o in view.unspent().filter(|o| o.position / LEAVES as u64 == at) {
            let leaf = o.position % LEAVES as u64;
            if leaf > QUEUED || (leaf == QUEUED && own) {
                continue;
            }
            self.notes.push(Received {
                asset: o.note.asset,
                units: o.note.value,
                block,
                public: leaf < QUEUED,
                leaf: o.position,
            });
        }
        let over = self.notes.len().saturating_sub(RECEIVED_MAX);
        self.notes.drain(..over);
        self.dropped = self.dropped.saturating_add(over as u64);
    }

    pub(crate) fn all(&self) -> (&[Received], u64) {
        (&self.notes, self.dropped)
    }
}
