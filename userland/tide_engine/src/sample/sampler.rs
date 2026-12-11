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
//! Greedy and seeded sampling over one row of logits.

use super::draw;
use alloc::vec::Vec;

const Q16_ONE: f32 = 65536.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sampling {
    pub seed: u64,
    /// Q16; 0 is greedy.
    pub temperature_16: u32,
    /// 0 keeps every candidate.
    pub top_k: u32,
    /// Q16, in 1..=65536.
    pub top_p_16: u32,
}

impl Sampling {
    pub const GREEDY: Sampling =
        Sampling { seed: 0, temperature_16: 0, top_k: 0, top_p_16: 1 << 16 };
}

/// The highest logit, the lowest id among equals.
fn argmax(logits: &[f32]) -> u32 {
    let mut best = 0;
    for (i, l) in logits.iter().enumerate() {
        if *l > logits[best] {
            best = i;
        }
    }
    best as u32
}

/// The token at absolute position `pos`.
pub fn sample(logits: &[f32], s: &Sampling, pos: u64) -> u32 {
    if s.temperature_16 == 0 {
        return argmax(logits);
    }
    let mut cand: Vec<(f32, u32)> =
        logits.iter().enumerate().map(|(i, l)| (*l, i as u32)).collect();
    cand.sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    if s.top_k != 0 {
        cand.truncate(s.top_k as usize);
    }
    let inv_t = Q16_ONE / s.temperature_16 as f32;
    let max = cand[0].0;
    let probs: Vec<f32> = cand.iter().map(|(l, _)| libm::expf((l - max) * inv_t)).collect();
    let total: f32 = probs.iter().sum();
    let cut = s.top_p_16 as f32 / Q16_ONE * total;
    let mut kept = 0;
    let mut running = 0f32;
    for p in &probs {
        running += p;
        kept += 1;
        if running >= cut {
            break;
        }
    }
    let target = draw(s.seed, pos) * running;
    let mut acc = 0f32;
    for (p, (_, id)) in probs.iter().zip(&cand).take(kept) {
        acc += p;
        if acc > target {
            return *id;
        }
    }
    cand[kept - 1].1
}
