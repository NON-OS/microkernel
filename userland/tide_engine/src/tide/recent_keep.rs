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
//! Keeping an expert in `Recent`: its buffers cut to their data and counted
//! by their allocations, room made by dropping the least recently used.

use super::recent::{Kept, Recent};
use super::SpanBuf;
use alloc::vec::Vec;

/// The bytes the buffers hold: their whole allocations.
pub(super) fn size(bufs: &[SpanBuf]) -> u64 {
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
    /// Keeps `layer` `expert`, read into `bufs`, making room by dropping
    /// the least recently used. Returns the buffers no longer held: those
    /// dropped, or `bufs` itself when it alone is over the budget or the
    /// expert is held already.
    pub fn keep(&mut self, layer: usize, expert: usize, bufs: Vec<SpanBuf>) -> Vec<SpanBuf> {
        self.keep_as(layer, expert, bufs, false)
    }

    pub(super) fn keep_as(
        &mut self,
        layer: usize,
        expert: usize,
        bufs: Vec<SpanBuf>,
        ahead: bool,
    ) -> Vec<SpanBuf> {
        let bufs: Vec<SpanBuf> = bufs.into_iter().map(trimmed).collect();
        let need = size(&bufs);
        if need > self.budget || self.holds(layer, expert) {
            return bufs;
        }
        let mut out = Vec::new();
        while self.held + need > self.budget {
            let Some(oldest) = self.coldest() else {
                break;
            };
            let gone = self.kept.swap_remove(oldest);
            self.held -= size(&gone.bufs);
            out.extend(gone.bufs);
        }
        self.held += need;
        self.kept.push(Kept { at: (layer, expert), used: self.clock, bufs, ahead, uses: 0 });
        out
    }

    /// The cache weighing how often an expert was asked for as well as how
    /// lately: its use count halving every `half_life` asks since its last.
    /// Off unless asked for; least recently used alone otherwise.
    pub fn frequent(mut self, half_life: u64) -> Recent {
        self.half_life = Some(half_life.max(1));
        self
    }

    /// The kept expert to drop first: the least recently used, or with a
    /// half-life the lowest decayed use count, the least recently used of
    /// those tied.
    fn coldest(&self) -> Option<usize> {
        let score = |k: &Kept| match self.half_life {
            Some(h) => {
                let halvings = (self.clock - k.used) / h;
                if halvings >= 32 {
                    0
                } else {
                    k.uses >> halvings
                }
            }
            None => 0,
        };
        (0..self.kept.len()).min_by_key(|&i| (score(&self.kept[i]), self.kept[i].used))
    }
}
