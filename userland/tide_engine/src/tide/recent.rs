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
//! Routed experts kept across waves within a byte budget: an expert a wave
//! read is kept whole, and a later wave whose rows choose it again reads it
//! from memory. When the budget is full the expert used least recently goes,
//! its buffers back to the reader. A kept buffer is cut down to its data
//! and counted by its allocation. Hits and misses are counted, so a run
//! says how often the cache saved a read.

use super::SpanBuf;
use crate::model::TensorRef;
use alloc::vec::Vec;

struct Kept {
    /// (layer, expert).
    at: (usize, usize),
    /// The clock when it was last asked for.
    used: u64,
    bufs: Vec<SpanBuf>,
}

pub struct Recent {
    budget: u64,
    held: u64,
    clock: u64,
    kept: Vec<Kept>,
    /// Experts asked for that were held.
    pub hits: u64,
    /// Experts asked for that had to be read.
    pub misses: u64,
}

/// The bytes the buffers hold: their whole allocations.
fn size(bufs: &[SpanBuf]) -> u64 {
    bufs.iter().map(|b| b.bytes.capacity() as u64).sum()
}

/// The buffer of a reader cut down to its data: a pooled buffer keeps the
/// allocation of the largest span it ever held, which a kept expert must
/// not.
fn trimmed(mut b: SpanBuf) -> SpanBuf {
    b.bytes.truncate(b.start + b.len);
    b.bytes.shrink_to_fit();
    b
}

impl Recent {
    /// A cache that holds at most `budget` bytes of experts.
    pub fn new(budget: u64) -> Recent {
        Recent { budget, held: 0, clock: 0, kept: Vec::new(), hits: 0, misses: 0 }
    }

    /// Whether `layer` `expert` is held: a hit stamps it as just used.
    pub fn ask(&mut self, layer: usize, expert: usize) -> bool {
        self.clock += 1;
        match self.kept.iter_mut().find(|k| k.at == (layer, expert)) {
            Some(k) => {
                k.used = self.clock;
                self.hits += 1;
                true
            }
            None => {
                self.misses += 1;
                false
            }
        }
    }

    /// Keeps `layer` `expert`, read into `bufs`, making room by dropping
    /// the least recently used. Returns the buffers no longer held: those
    /// dropped, or `bufs` itself when it alone is over the budget or the
    /// expert is held already.
    pub fn keep(&mut self, layer: usize, expert: usize, bufs: Vec<SpanBuf>) -> Vec<SpanBuf> {
        let bufs: Vec<SpanBuf> = bufs.into_iter().map(trimmed).collect();
        let need = size(&bufs);
        if need > self.budget || self.kept.iter().any(|k| k.at == (layer, expert)) {
            return bufs;
        }
        let mut out = Vec::new();
        while self.held + need > self.budget {
            let Some(oldest) = (0..self.kept.len()).min_by_key(|&i| self.kept[i].used) else {
                break;
            };
            let gone = self.kept.swap_remove(oldest);
            self.held -= size(&gone.bufs);
            out.extend(gone.bufs);
        }
        self.held += need;
        self.kept.push(Kept { at: (layer, expert), used: self.clock, bufs });
        out
    }

    /// The bytes held now.
    pub fn held(&self) -> u64 {
        self.held
    }

    /// The experts held now.
    pub fn len(&self) -> usize {
        self.kept.len()
    }

    pub fn is_empty(&self) -> bool {
        self.kept.is_empty()
    }

    pub(super) fn find(&self, t: &TensorRef) -> Option<&SpanBuf> {
        self.kept.iter().flat_map(|k| k.bufs.iter()).find(|b| b.holds(t))
    }
}
