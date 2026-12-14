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
//! What the crew did, counted so a booted run can say where the time of
//! a step went: the rounds posted, their chunks and those the poster ran
//! itself, the rounds it closed with a worker still inside, how often a
//! thread parked, and how often a wake was asked of the host. Only the
//! poster counts rounds and chunks, so the counters cost a step nothing
//! that another thread contends for.

use super::crew_state::{Crew, Park};
use core::sync::atomic::{AtomicU64, Ordering};

pub(super) struct Tally {
    pub(super) rounds: AtomicU64,
    pub(super) chunks: AtomicU64,
    pub(super) own: AtomicU64,
    pub(super) waited: AtomicU64,
    pub(super) naps: AtomicU64,
    pub(super) wakes: AtomicU64,
}

impl Tally {
    pub(super) const fn new() -> Self {
        Tally {
            rounds: AtomicU64::new(0),
            chunks: AtomicU64::new(0),
            own: AtomicU64::new(0),
            waited: AtomicU64::new(0),
            naps: AtomicU64::new(0),
            wakes: AtomicU64::new(0),
        }
    }

    /// Adds `n` to the counter `c`.
    pub(super) fn add(c: &AtomicU64, n: u64) {
        c.fetch_add(n, Ordering::Relaxed);
    }
}

/// The counts of a crew at one moment; `since` gives those between two.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub rounds: u64,
    pub chunks: u64,
    pub own: u64,
    pub waited: u64,
    pub naps: u64,
    pub wakes: u64,
}

impl Counts {
    pub fn since(self, b: Counts) -> Counts {
        Counts {
            rounds: self.rounds - b.rounds,
            chunks: self.chunks - b.chunks,
            own: self.own - b.own,
            waited: self.waited - b.waited,
            naps: self.naps - b.naps,
            wakes: self.wakes - b.wakes,
        }
    }
}

impl core::fmt::Display for Counts {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{} rounds, {} chunks, {} run by workers; {} rounds waited on a worker, {} naps, {} wakes",
            self.rounds,
            self.chunks,
            self.chunks - self.own,
            self.waited,
            self.naps,
            self.wakes,
        )
    }
}

impl<P: Park> Crew<P> {
    /// What the crew has done since it was made.
    pub fn counts(&self) -> Counts {
        let t = &self.tally;
        let r = |c: &AtomicU64| c.load(Ordering::Relaxed);
        Counts {
            rounds: r(&t.rounds),
            chunks: r(&t.chunks),
            own: r(&t.own),
            waited: r(&t.waited),
            naps: r(&t.naps),
            wakes: r(&t.wakes),
        }
    }
}
