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
//! A weight tensor times a batch of activations: the batch quantized once,
//! each weight row read once and met by every row of the batch. This is the
//! heart of a wave: the cost of reading a row is shared by all who ride it.

use super::Ctx;
use crate::model::TensorRef;
use crate::quant::Act;
use alloc::vec;
use alloc::vec::Vec;

/// Weight rows one worker takes at a time.
const ROWS_PER_TASK: usize = 16;

/// `xs` holds `xs.len() / t.row_len` activation rows; the result holds, for
/// each of them in order, `t.rows` outputs.
pub fn matmul(cx: Ctx, t: &TensorRef, xs: &[f32]) -> Vec<f32> {
    let (pool, store, k) = (cx.pool, cx.store, cx.kernels);
    let acts: Vec<Act> = xs.chunks_exact(t.row_len).map(|x| Act::quantize(t.ty, x)).collect();
    let batch = acts.len();
    let (w, row_bytes) = (store.bytes(t), t.row_bytes());
    // Laid out weight row by weight row, so each task owns a contiguous run.
    let mut by_row = vec![0f32; t.rows * batch];
    pool.chunks(&mut by_row, ROWS_PER_TASK * batch, &|task, out| {
        for (i, o) in out.chunks_exact_mut(batch).enumerate() {
            let r = task * ROWS_PER_TASK + i;
            let row = &w[r * row_bytes..(r + 1) * row_bytes];
            for (v, act) in o.iter_mut().zip(&acts) {
                *v = act.dot(k, row);
            }
        }
    });
    let mut out = vec![0f32; t.rows * batch];
    for (r, col) in by_row.chunks_exact(batch).enumerate() {
        for (b, v) in col.iter().enumerate() {
            out[b * t.rows + r] = *v;
        }
    }
    out
}
