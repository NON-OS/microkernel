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
//! read is kept whole, and a later wave choosing it again reads it from
//! memory. A full budget drops the least recently used, or on request the
//! least often used of late (recent_keep.rs); an expert may be read ahead on
//! a prediction (recent_ahead.rs). Hits and misses are counted.

use super::SpanBuf;
use crate::model::TensorRef;
use alloc::vec::Vec;

pub(super) struct Kept {
    /// (layer, expert).
    pub(super) at: (usize, usize),
    /// The clock when it was last asked for.
    pub(super) used: u64,
    pub(super) bufs: Vec<SpanBuf>,
    /// Read ahead on a prediction and not yet asked for.
    pub(super) ahead: bool,
    /// Times asked for since kept.
    pub(super) uses: u32,
}

pub struct Recent {
    pub(super) budget: u64,
    pub(super) held: u64,
    pub(super) clock: u64,
    pub(super) kept: Vec<Kept>,
    /// Experts read ahead and not yet taken: each (layer, expert) and its
    /// spans, in the order their reads were started.
    pub(super) pending: Vec<((usize, usize), usize)>,
    /// Experts asked for that were held.
    pub hits: u64,
    /// Experts asked for that had to be read.
    pub misses: u64,
    /// Experts read ahead on a prediction.
    pub predicted: u64,
    /// Experts read ahead that a wave then asked for.
    pub predicted_used: u64,
    /// Whether a layer reads the next its predicted experts ahead.
    pub(super) predict: bool,
    /// Asks over which a use count halves (`frequent`); None: LRU alone.
    pub(super) half_life: Option<u64>,
}

impl Recent {
    /// A cache that holds at most `budget` bytes of experts.
    pub fn new(budget: u64) -> Recent {
        Recent {
            budget,
            held: 0,
            clock: 0,
            kept: Vec::new(),
            pending: Vec::new(),
            hits: 0,
            misses: 0,
            predicted: 0,
            predicted_used: 0,
            predict: false,
            half_life: None,
        }
    }

    /// The cache, with each layer whose next one is held reading that
    /// layer predicted experts ahead (recent_ahead.rs).
    pub fn predicting(mut self) -> Recent {
        self.predict = true;
        self
    }

    /// Whether `layer` `expert` is held: a hit stamps it as just used.
    pub fn ask(&mut self, layer: usize, expert: usize) -> bool {
        self.clock += 1;
        match self.kept.iter_mut().find(|k| k.at == (layer, expert)) {
            Some(k) => {
                k.used = self.clock;
                k.uses = k.uses.saturating_add(1);
                self.hits += 1;
                self.predicted_used += u64::from(core::mem::take(&mut k.ahead));
                true
            }
            None => {
                self.misses += 1;
                false
            }
        }
    }

    /// Whether `layer` `expert` is held, counting nothing.
    pub fn holds(&self, layer: usize, expert: usize) -> bool {
        self.kept.iter().any(|k| k.at == (layer, expert))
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
