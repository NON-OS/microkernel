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
//! Agents as processes: a session not riding the waves can sleep, its cache

//! A model split by layers between the two machines of a pair. The first
//! machine embeds the tokens and runs the first `at` layers, the hidden
//! states cross to the second, and the second runs the rest and the
//! logits. Each machine needs only the tensors of its own layers, so the
//! pair runs a model neither holds whole. The states cross as the bits
//! they are, so the logits are the logits of the model run in one place,
//! and everything the engine makes of them is unchanged: the tokens, the
//! drafts, the receipts.

use super::runner::Runner;
use crate::forward::{embed, forward_span, logits, Ctx, Row};
use crate::kv::KvCache;
use crate::tide::IoError;
use alloc::vec::Vec;

/// What carries hidden states to the other machine: they come back as
/// they arrived there, or the link failed.
pub type Cross<'a> = &'a mut dyn FnMut(Vec<f32>) -> Result<Vec<f32>, IoError>;

pub struct Split<'a> {
    /// The machine that runs layers `0..at`, and its tensors.
    pub first: Ctx<'a>,
    /// The machine that runs layers `at..` and the logits.
    pub second: Ctx<'a>,
    pub at: usize,
    pub cross: Cross<'a>,
}

impl Runner for Split<'_> {
    fn run(
        &mut self,
        rows: &[Row],
        tokens: &[u32],
        kvs: &mut [KvCache],
        logits_for: &[usize],
    ) -> Result<Vec<f32>, IoError> {
        let (layers, e) = (self.first.cfg.n_layer, self.first.cfg.n_embd);
        let at = self.at.min(layers);
        let mut h = embed(self.first.store, self.first.refs, tokens);
        forward_span(self.first, rows, &mut h, kvs, 0..at);
        let mut h = (self.cross)(h)?;
        // States of another shape are not the states that were sent.
        if h.len() != rows.len() * e {
            return Err(IoError::Range);
        }
        forward_span(self.second, rows, &mut h, kvs, at..layers);
        let picked: Vec<f32> =
            logits_for.iter().flat_map(|r| h[r * e..(r + 1) * e].iter().copied()).collect();
        Ok(logits(self.second, &picked))
    }

    fn bytes_streamed(&self) -> u64 {
        0
    }
}
