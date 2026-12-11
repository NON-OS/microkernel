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
//! The units of the output matrix: the rows that need logits normed once, and
//! each chunk of the rows of the vocabulary applied to them.

use crate::forward::{matmul, rms_norm, Ctx};
use alloc::vec::Vec;

/// Writes the logits of vocabulary rows `first..first + n` for each row
/// `logits_for` names. The normed hidden states are computed afresh per
/// chunk: a chunk is a layer worth of reading, a norm a few microseconds.
pub fn head(
    cx: Ctx,
    out_norm: &[f32],
    h: &[f32],
    logits_for: &[usize],
    first: usize,
    n: usize,
    logits: &mut [f32],
) {
    let c = cx.cfg;
    let x: Vec<f32> = logits_for
        .iter()
        .flat_map(|r| {
            let mut o = alloc::vec![0f32; c.n_embd];
            rms_norm(&h[r * c.n_embd..(r + 1) * c.n_embd], out_norm, c.rms_eps, &mut o);
            o
        })
        .collect();
    let part = matmul(cx, &cx.refs.output.row_range(first, n), &x);
    for (row, p) in logits.chunks_exact_mut(c.n_vocab).zip(part.chunks_exact(n)) {
        row[first..first + n].copy_from_slice(p);
    }
}
