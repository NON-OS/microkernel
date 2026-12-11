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
/// 2^-24: half the last place of 1.0.
const LIGHT: f32 = 1.0 / 16_777_216.0;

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

/// The candidates in the order the spec ranks them: higher logit first, lower
/// id among equals.
fn ranked(a: &(f32, u32, f32), b: &(f32, u32, f32)) -> core::cmp::Ordering {
    b.0.total_cmp(&a.0).then(a.1.cmp(&b.1))
}

/// The candidates `sample` can weigh, ranked, with their weights. The top
/// candidate weighs exactly 1, so every running sum is at least 1 and a
/// weight below 2^-24, less than half its last place, leaves it unchanged;
/// such candidates rank below every heavier one, so leaving them out before
/// ranking changes no draw. Ranking only the `top_k` head changes none
/// either.
fn weighed(logits: &[f32], s: &Sampling) -> Vec<(f32, u32, f32)> {
    let inv_t = Q16_ONE / s.temperature_16 as f32;
    let max = logits.iter().copied().max_by(f32::total_cmp).unwrap_or(0.0);
    let mut cand: Vec<(f32, u32, f32)> = logits
        .iter()
        .enumerate()
        .filter_map(|(i, l)| {
            let x = (l - max) * inv_t;
            // expf(-17) is below LIGHT, so these need no exponential.
            if x < -17.0 {
                return None;
            }
            let w = libm::expf(x);
            (w >= LIGHT || w.is_nan()).then_some((*l, i as u32, w))
        })
        .collect();
    let k = s.top_k as usize;
    if k != 0 && k < cand.len() {
        cand.select_nth_unstable_by(k - 1, ranked);
        cand.truncate(k);
    }
    cand.sort_unstable_by(ranked);
    cand
}

/// The token at absolute position `pos`.
pub fn sample(logits: &[f32], s: &Sampling, pos: u64) -> u32 {
    if s.temperature_16 == 0 {
        return argmax(logits);
    }
    let cand = weighed(logits, s);
    if cand.is_empty() {
        return argmax(logits);
    }
    let total: f32 = cand.iter().map(|c| c.2).sum();
    let cut = s.top_p_16 as f32 / Q16_ONE * total;
    let mut kept = 0;
    let mut running = 0f32;
    for c in &cand {
        running += c.2;
        kept += 1;
        if running >= cut {
            break;
        }
    }
    let target = draw(s.seed, pos) * running;
    let mut acc = 0f32;
    for c in cand.iter().take(kept) {
        acc += c.2;
        if acc > target {
            return c.1;
        }
    }
    cand[kept - 1].1
}
