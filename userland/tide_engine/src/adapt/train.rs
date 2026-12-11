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
//! Training a head adapter on the tokens of the target model. Each example is
//! a place the drafter was asked to propose: its normed final hidden state,
//! its CANDIDATES highest logits, the best logit past them, and the token
//! the target made there. The adapter re-ranks the candidates; training
//! lowers the cross-entropy of the target token among them by plain
//! gradient descent, example after example in their order, from a seeded
//! start, so the same examples give the same adapter byte for byte on any
//! machine (the expf of libm, no fused multiply-add). Acceptance, the share of
//! examples where the adapted drafter proposes the token of the target, is what
//! decides whether an adapter is kept.

use super::head::{Head, CANDIDATES, RANK};
use super::top::top;
use crate::forward::{logits, rms_norm, Ctx};
use alloc::vec;
use alloc::vec::Vec;

pub struct Example {
    pub x: Vec<f32>,
    /// The candidates and their base logits, highest first.
    pub cand: Vec<(u32, f32)>,
    /// The highest token past the candidates, and its logit.
    pub floor: (u32, f32),
    pub target: u32,
}

/// The example at final hidden state `h` (one row of n_embd) of the
/// drafter `cx`, where the target made `target`.
pub fn example(cx: Ctx, h: &[f32], target: u32) -> Example {
    let w = cx.store.f32s(&cx.refs.out_norm);
    let mut x = vec![0f32; h.len()];
    rms_norm(h, &w, cx.cfg.rms_eps, &mut x);
    let row = logits(cx, h);
    let best = top(&row, CANDIDATES + 1);
    let at = |i: &u32| (*i, row[*i as usize]);
    let cand: Vec<(u32, f32)> = best.iter().take(CANDIDATES).map(at).collect();
    let floor = best.get(CANDIDATES).map_or((0, f32::NEG_INFINITY), at);
    Example { x, cand, floor, target }
}

/// The token the adapted drafter proposes at `e`.
pub fn predict(head: &Head, e: &Example) -> u32 {
    let u = head.code(&e.x);
    let mut best = (e.floor.0, e.floor.1);
    for &(c, v) in &e.cand {
        let z = v + head.delta(c, &u);
        if z > best.1 || (z == best.1 && best.0 == e.floor.0) {
            best = (c, z);
        }
    }
    best.0
}

/// How many of `examples` the adapted drafter gets right.
pub fn accepted(head: &Head, examples: &[Example]) -> usize {
    examples.iter().filter(|e| predict(head, e) == e.target).count()
}

/// `epochs` passes of gradient descent at rate `lr` over the examples
/// whose target is among their candidates (the adapter can move no other).
pub fn train(head: &mut Head, examples: &[Example], epochs: usize, lr: f32) {
    let n = head.n_embd;
    for _ in 0..epochs {
        for e in examples.iter().filter(|e| e.cand.iter().any(|(c, _)| *c == e.target)) {
            let u = head.code(&e.x);
            let z: Vec<f32> = e.cand.iter().map(|&(c, v)| v + head.delta(c, &u)).collect();
            let max = z.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            let p: Vec<f32> = z.iter().map(|z| libm::expf(z - max)).collect();
            let sum: f32 = p.iter().sum();
            // d loss / d z_j = p_j - [c_j is the target].
            let mut du = [0f32; RANK];
            for (&(c, _), pj) in e.cand.iter().zip(&p) {
                let g = pj / sum - if c == e.target { 1.0 } else { 0.0 };
                let row = &mut head.b[c as usize * RANK..][..RANK];
                for k in 0..RANK {
                    du[k] += g * row[k];
                    row[k] -= lr * g * u[k];
                }
            }
            for (k, row) in head.a.chunks_exact_mut(n).enumerate() {
                row.iter_mut().zip(&e.x).for_each(|(w, x)| *w -= lr * du[k] * x);
            }
        }
    }
}
