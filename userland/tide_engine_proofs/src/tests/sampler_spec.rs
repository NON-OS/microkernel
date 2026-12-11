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
//! The sampler draws what the full ranking draws of the spec, though it ranks
//! only the candidates a draw can reach.

use tide_engine::sample::{draw, sample, splitmix64, Sampling};

/// The sampler as docs/abi/engine.md words it: rank every logit, keep the
/// `top_k` head, weigh, cut at `top_p`, draw.
fn spec(logits: &[f32], s: &Sampling, pos: u64) -> u32 {
    let mut cand: Vec<(f32, u32)> =
        logits.iter().enumerate().map(|(i, l)| (*l, i as u32)).collect();
    cand.sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    if s.top_k != 0 {
        cand.truncate(s.top_k as usize);
    }
    let inv_t = 65536.0 / s.temperature_16 as f32;
    let probs: Vec<f32> = cand.iter().map(|(l, _)| libm::expf((l - cand[0].0) * inv_t)).collect();
    let total: f32 = probs.iter().sum();
    let cut = s.top_p_16 as f32 / 65536.0 * total;
    let (mut kept, mut running) = (0, 0f32);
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

#[test]
fn ranking_only_the_weighted_head_draws_what_the_spec_draws() {
    let mut state = 11u64;
    for round in 0..40u64 {
        let vocab = 500 + (round as usize * 977) % 5000;
        let spread = [0.5f32, 4.0, 30.0, 200.0][round as usize % 4];
        let logits: Vec<f32> = (0..vocab)
            .map(|_| {
                state = splitmix64(state);
                let u = (state >> 40) as f32 / 16_777_216.0;
                if state & 7 == 0 {
                    3.0
                } else {
                    (u - 0.5) * spread
                }
            })
            .collect();
        for &(t, k, p) in &[
            (65536, 0, 65536),
            (13107, 0, 58982),
            (98304, 40, 62259),
            (65536, 1, 65536),
            (6554, 7, 32768),
        ] {
            let s = Sampling { seed: round, temperature_16: t, top_k: k, top_p_16: p };
            for pos in 0..25 {
                assert_eq!(
                    sample(&logits, &s, pos),
                    spec(&logits, &s, pos),
                    "round {round} {s:?} pos {pos}"
                );
            }
        }
    }
}
