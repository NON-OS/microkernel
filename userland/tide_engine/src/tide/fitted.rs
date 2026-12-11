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
//! Fitted models for a mixture of experts: which experts a machine work
//! chooses, counted over real waves, and the most chosen kept in memory.
//! A fitted model computes exactly what the full model does, its other
//! experts read through the tide when a row chooses one, so it passes
//! every test the full model passes; it is smaller to keep and faster.

use crate::forward::Routes;
use alloc::vec;
use alloc::vec::Vec;
use nonos_hash::Sha256;

const DOMAIN: &[u8] = b"tide.fitted.v1";

/// How often the experts of each layer were chosen.
pub struct Profile {
    pub counts: Vec<Vec<u64>>,
}

impl Profile {
    pub fn new(layers: usize, experts: usize) -> Profile {
        Profile { counts: vec![vec![0; experts]; layers] }
    }

    pub fn record(&mut self, layer: usize, routes: &Routes) {
        if let Some(c) = self.counts.get_mut(layer) {
            routes.picks.iter().for_each(|(e, _)| c[*e] += 1);
        }
    }

    /// The most chosen experts, as many as `budget` bytes hold at
    /// `expert_bytes` each; an expert never chosen is never kept.
    pub fn fit(&self, budget: u64, expert_bytes: u64) -> Fitted {
        let mut all: Vec<(u64, usize, usize)> = Vec::new();
        for (l, c) in self.counts.iter().enumerate() {
            all.extend(c.iter().enumerate().filter(|(_, n)| **n > 0).map(|(e, n)| (*n, l, e)));
        }
        // Most chosen first; among equals, the lower layer and expert.
        all.sort_by(|a, b| b.0.cmp(&a.0).then((a.1, a.2).cmp(&(b.1, b.2))));
        let take = (budget / expert_bytes.max(1)) as usize;
        let mut keep = vec![Vec::new(); self.counts.len()];
        for (_, l, e) in all.into_iter().take(take) {
            keep[l].push(e);
        }
        keep.iter_mut().for_each(|k| k.sort_unstable());
        Fitted { keep }
    }
}

/// Per layer, the experts a fitted model keeps in memory, ascending.
impl Profile {
    /// Each layer `k` most chosen experts, in ascending order; among
    /// equals, the lower. A layer no row routed through keeps none.
    pub fn top(&self, k: usize) -> Fitted {
        let keep = self
            .counts
            .iter()
            .map(|c| {
                if c.iter().all(|n| *n == 0) {
                    return Vec::new();
                }
                let mut order: Vec<usize> = (0..c.len()).collect();
                order.sort_by(|a, b| c[*b].cmp(&c[*a]).then(a.cmp(b)));
                let mut kept: Vec<usize> = order.into_iter().take(k).collect();
                kept.sort_unstable();
                kept
            })
            .collect();
        Fitted { keep }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fitted {
    pub keep: Vec<Vec<usize>>,
}

impl Fitted {
    /// The digest receipts name a fitted model by: those of the full model, and
    /// every layer kept experts.
    pub fn digest(&self, model_sha256: &[u8; 32]) -> [u8; 32] {
        let mut h = Sha256::new();
        h.update(DOMAIN);
        h.update(model_sha256);
        for k in &self.keep {
            h.update(&(k.len() as u32).to_le_bytes());
            k.iter().for_each(|e| h.update(&(*e as u32).to_le_bytes()));
        }
        h.finalize()
    }

    pub fn experts(&self) -> usize {
        self.keep.iter().map(Vec::len).sum()
    }
}
