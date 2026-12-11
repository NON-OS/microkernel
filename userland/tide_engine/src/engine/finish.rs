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
//! After a wave: each rider samples the token at each position it holds
//! logits for, keeps the proposals of its draft while they match, and a request
//! that is done gets its receipt.

use super::runner::Runner;
use super::{Engine, WavePlan};
use crate::sample::sample;
use crate::tide::IoError;
use alloc::vec::Vec;
use tide_abi::EndState;

impl Engine {
    /// Runs one wave of at most `width` sessions (more when wave and
    /// interactive sessions alone exceed it), the draft proposing first when
    /// there is one, and returns the tokens it made.
    pub fn step(
        &mut self,
        runner: &mut dyn Runner,
        draft: Option<&mut dyn Runner>,
        width: usize,
    ) -> Result<usize, IoError> {
        let chosen = self.chosen(width);
        if let Some(d) = draft {
            self.propose(d, &chosen)?;
        }
        let plan = self.plan_rows(&chosen);
        if plan.rows.is_empty() {
            return Ok(0);
        }
        let logits = runner.run(&plan.rows, &plan.tokens, &mut self.kvs, &plan.logits_for)?;
        self.waves += 1;
        Ok(self.finish(&plan, &logits))
    }

    fn finish(&mut self, plan: &WavePlan, logits: &[f32]) -> usize {
        let (n_vocab, n_ctx, wave) = (self.cfg.n_vocab, self.cfg.n_ctx, self.waves);
        let mut rows = logits.chunks_exact(n_vocab);
        let mut made = 0;
        for (i, n) in plan.riders.iter().copied() {
            let base = self.base_for(&self.sessions[i].spec);
            let s = &mut self.sessions[i];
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
                self.keep_receipt(id, receipt);
            }
        }
        self.tokens += made as u64;
        made
    }
}
