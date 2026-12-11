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

//! Every outgoing destination net.l2 has sent to since boot, one entry per
//! sender and destination, with when it was first and last sent to (ms
//! since boot) and how much went. Held in memory only and never written anywhere: it ends with
//! the boot.

use crate::flow::{By, Dest};

/// The most destinations held. Past it the one sent to longest ago is
/// dropped, and `dropped` counts it, so the page says the list is not whole.
pub const CAP: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Entry {
    pub by: By,
    pub dest: Dest,
    pub first_ms: u64,
    pub last_ms: u64,
    pub frames: u32,
    pub bytes: u64,
}

pub struct Ledger {
    entries: [Option<Entry>; CAP],
    /// Destinations dropped to make room, since boot.
    pub dropped: u32,
}

impl Ledger {
    pub const fn new() -> Self {
        Self { entries: [None; CAP], dropped: 0 }
    }

    /// Counts a frame of `len` bytes from `by` to `dest`, sent at `now`.
    pub fn note(&mut self, by: By, dest: Dest, len: usize, now: u64) {
        let len = len as u64;
        if let Some(e) = self.entries.iter_mut().flatten().find(|e| e.by == by && e.dest == dest) {
            e.last_ms = now;
            e.frames = e.frames.saturating_add(1);
            e.bytes = e.bytes.saturating_add(len);
            return;
        }
        let fresh = Entry { by, dest, first_ms: now, last_ms: now, frames: 1, bytes: len };
        let slot = match self.entries.iter().position(Option::is_none) {
            Some(i) => i,
            None => {
                self.dropped = self.dropped.saturating_add(1);
                self.oldest()
            }
        };
        self.entries[slot] = Some(fresh);
    }

    /// The entries held, in the order they were first sent to.
    pub fn entries(&self) -> impl Iterator<Item = &Entry> {
        let mut order: [usize; CAP] = core::array::from_fn(|i| i);
        let key = |i: &usize| self.entries[*i].map_or(u64::MAX, |e| e.first_ms);
        order.sort_unstable_by_key(|i| (key(i), *i));
        order.into_iter().filter_map(move |i| self.entries[i].as_ref())
    }

    fn oldest(&self) -> usize {
        (0..CAP).min_by_key(|&i| self.entries[i].map_or(0, |e| e.last_ms)).unwrap_or(0)
    }
}
