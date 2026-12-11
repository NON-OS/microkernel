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
//! The logits of a wave turned into tokens: each rider samples the positions
//! it holds logits for, keeps the proposals of its draft while they match, and
//! a request that is done gets its receipt.

use super::{Engine, WavePlan};
use crate::sample::sample;
use alloc::vec::Vec;
use tide_abi::EndState;

impl Engine {
    /// Samples the logits rows of each rider, keeps the draft proposals the
    /// model agreed with, and gives a finished request its receipt; the
    /// tokens made.
    pub(super) fn finish(&mut self, plan: &WavePlan, logits: &[f32]) -> usize {
        let (n_vocab, n_ctx, wave) = (self.cfg.n_vocab, self.cfg.n_ctx, self.waves);
        let mut rows = logits.chunks_exact(n_vocab);
        let mut made = 0;
        for (i, n, written) in plan.riders.iter().copied() {
            let base = self.base_for(&self.sessions[i].spec);
            let s = &mut self.sessions[i];
            if written < s.uncached().len() {
                // Part of a long prompt: written, nothing sampled yet.
                s.cached += written;
                continue;
            }
            let start = s.context.len();
            let proposed = core::mem::take(&mut s.draft.proposed);
            let Some(r) = s.request.as_mut() else { continue };
            // Every rider takes exactly its own logits rows, whatever it keeps.
            let mine: Vec<&[f32]> = rows.by_ref().take(n).collect();
            // Proposals the model agreed with: their cache rows stay valid.
            let mut kept = 0;
            for (j, l) in mine.into_iter().enumerate() {
                if !r.running() {
                    break;
                }
                let token = sample(l, &r.sampling, (start + j) as u64);
                s.context.push(token);
                r.produced.push(token);
                r.last_wave = wave;
                made += 1;
                if r.stop.contains(&token) {
                    r.state = EndState::Stop;
                } else if r.produced.len() as u32 >= r.max_new {
                    r.state = EndState::Length;
                } else if s.context.len() >= n_ctx {
                    r.state = EndState::Context;
                }
                if proposed.get(j) != Some(&token) {
                    break;
                }
                kept += 1;
            }
            if n == 0 && r.produced.len() as u32 >= r.max_new {
                r.state = EndState::Length;
            }
            s.cached = start + kept;
            self.kvs[s.slot].truncate(s.cached);
            s.draft.cached = s.draft.cached.min(s.cached);
            if let Some((_, kvs)) = &mut self.draft {
                kvs[s.slot].truncate(s.draft.cached);
            }
            self.accepted += kept as u64;
            if !r.running() {
                let (id, receipt) = (r.id, r.receipt(&base));
                let answer = r.memo.map(|k| (k, r.produced.clone(), r.state));
                if self.draft.is_some() && matches!(r.state, EndState::Length | EndState::Stop) {
                    self.lessons.keep(&s.context, r.produced.len());
                }
                self.keep_receipt(id, receipt);
                if let Some((k, tokens, end)) = answer {
                    self.memo.keep(k, &tokens, end);
                }
            }
        }
        self.tokens += made as u64;
        made
    }
}
