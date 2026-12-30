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
//! What runs a wave rows through the model: the whole model in memory, or
//! the tide reading it unit by unit.

use crate::adapt::{Head, Lesson, Night};
use crate::forward::{forward_between, logits, normed, Ctx, Row};
use crate::kv::KvCache;
use crate::tide::{wave, IoError, Prefetch, Tide};
use alloc::vec::Vec;

pub trait Runner {
    /// Runs `rows` (the i-th carrying `tokens[i]`) through every layer and
    /// returns the logits of the rows `logits_for` names, in that order.
    fn run(
        &mut self,
        rows: &[Row],
        tokens: &[u32],
        kvs: &mut [KvCache],
        logits_for: &[usize],
    ) -> Result<Vec<f32>, IoError>;

    /// Bytes read from the drive so far: 0 for a resident model.
    fn bytes_streamed(&self) -> u64;

    /// The night of a drafter (`adapt::night`) on `lessons`, keeping the adapter
    /// it ends with when that does better; None from a runner that cannot
    /// learn, which drafts as it did.
    fn learn(&mut self, lessons: &[Lesson], seed: u64, model_sha256: [u8; 32]) -> Option<Night> {
        let _ = (lessons, seed, model_sha256);
        None
    }
}

pub struct Resident<'a> {
    pub cx: Ctx<'a>,
    /// Called after each layer, as `Tide::between` is after each unit.
    pub between: Option<&'a dyn Fn()>,
    /// The head of a drafter adapter, applied to every row of logits.
    pub head: Option<&'a Head>,
}

impl<'a> Resident<'a> {
    pub fn new(cx: Ctx<'a>) -> Resident<'a> {
        Resident { cx, between: None, head: None }
    }
}

/// `logits` with `head` corrections, rows of hidden states `h` in.
pub fn adapted(cx: Ctx, h: &[f32], head: Option<&Head>) -> Vec<f32> {
    let mut out = logits(cx, h);
    if let Some(head) = head {
        let x = normed(cx, h);
        let rows = x.chunks_exact(cx.cfg.n_embd).zip(out.chunks_exact_mut(cx.cfg.n_vocab));
        rows.for_each(|(x, l)| head.apply(x, l));
    }
    out
}

impl Runner for Resident<'_> {
    fn run(
        &mut self,
        rows: &[Row],
        tokens: &[u32],
        kvs: &mut [KvCache],
        logits_for: &[usize],
    ) -> Result<Vec<f32>, IoError> {
        let h = forward_between(self.cx, rows, tokens, kvs, self.between)?;
        let e = self.cx.cfg.n_embd;
        let picked: Vec<f32> =
            logits_for.iter().flat_map(|r| h[r * e..(r + 1) * e].iter().copied()).collect();
        Ok(adapted(self.cx, &picked, self.head))
    }

    fn bytes_streamed(&self) -> u64 {
        0
    }
}

pub struct Streamed<'a> {
    pub tide: Tide<'a>,
    pub io: &'a mut dyn Prefetch,
}

impl Runner for Streamed<'_> {
    fn run(
        &mut self,
        rows: &[Row],
        tokens: &[u32],
        kvs: &mut [KvCache],
        logits_for: &[usize],
    ) -> Result<Vec<f32>, IoError> {
        wave(&self.tide, self.io, rows, tokens, kvs, logits_for)
    }

    fn bytes_streamed(&self) -> u64 {
        self.io.bytes_read()
    }
}
