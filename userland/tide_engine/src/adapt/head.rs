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
//! The head of a drafter adapter: a low-rank correction to its output
//! projection, applied where it decides the draft. For the base model
//! CANDIDATES highest logits, candidate c logit gains B[c]·(A·x), x the
//! normed final hidden state; every other logit is that of the base model. A
//! (RANK×n_embd) and B (n_vocab×RANK) are trained on the target model
//! tokens (`train`), so the draft the wave checks agrees with the target
//! more often. Nothing else of the drafter changes, and the wave keeps only
//! tokens the target makes, so an adapter changes no output, only how many
//! tokens a wave keeps.

use super::top::top;
use alloc::vec;
use alloc::vec::Vec;

/// The adapter rank, and the base candidates it re-ranks.
pub const RANK: usize = 8;
pub const CANDIDATES: usize = 64;

#[derive(Clone, Debug, PartialEq)]
pub struct Head {
    /// The drafter it was trained on, by the digest receipts name it by.
    pub model_sha256: [u8; 32],
    pub n_embd: usize,
    pub n_vocab: usize,
    /// RANK rows of n_embd, then n_vocab rows of RANK.
    pub a: Vec<f32>,
    pub b: Vec<f32>,
}

impl Head {
    /// An adapter that changes nothing: B zero, as training starts.
    pub fn new(model_sha256: [u8; 32], n_embd: usize, n_vocab: usize, seed: u64) -> Head {
        let mut s = seed;
        let a = (0..RANK * n_embd)
            .map(|_| {
                s = crate::sample::splitmix64(s);
                // Uniform in ±1/sqrt(n_embd), from the top 24 bits.
                ((s >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0) / libm::sqrtf(n_embd as f32)
            })
            .collect();
        Head { model_sha256, n_embd, n_vocab, a, b: vec![0.0; n_vocab * RANK] }
    }

    /// A·x, the rank-sized code of a normed hidden state.
    pub fn code(&self, x: &[f32]) -> [f32; RANK] {
        let mut u = [0f32; RANK];
        for (k, row) in self.a.chunks_exact(self.n_embd).enumerate() {
            u[k] = row.iter().zip(x).map(|(w, v)| w * v).sum();
        }
        u
    }

    /// The correction of Candidate `c` for code `u`.
    pub fn delta(&self, c: u32, u: &[f32; RANK]) -> f32 {
        let row = &self.b[c as usize * RANK..][..RANK];
        row.iter().zip(u).map(|(w, v)| w * v).sum()
    }

    /// Adds the corrections to `logits` (one row of n_vocab) for normed
    /// hidden state `x`, on the CANDIDATES of the row highest.
    pub fn apply(&self, x: &[f32], logits: &mut [f32]) {
        let u = self.code(x);
        for c in top(logits, CANDIDATES) {
            logits[c as usize] += self.delta(c, &u);
        }
    }
}
