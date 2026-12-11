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

use super::matmul_acts::{by_acts, serves, Inputs};
use super::prepared::{prepare, Prepared};
use super::Ctx;
use crate::kernels::TILE_ROWS;
use crate::model::TensorRef;
use crate::quant::Act;
use alloc::vec;
use alloc::vec::Vec;

/// Weight rows one worker takes at a time: the rows of a tile pass.
const ROWS_PER_TASK: usize = TILE_ROWS;

/// Weight rows one worker takes when the packed batch is more than half
/// a core L2 (the rest for the weights) and so is not kept there between
/// tasks: four tiles, so each pair of packed activation groups is read
/// once and met by all four from cache. Smaller batches stay cached, and
/// single tiles keep more tasks to share out.
const TILED_ROWS_PER_TASK: usize = 4 * TILE_ROWS;

/// Activations one weight row meets at a time: 32 rows of the widest
/// model activations fit the L2 of a core beside the weights.
const ACTS_PER_TILE: usize = 32;

/// Activations one transposing task writes: one cache line of each
/// the outputs of weight row.
const TRANSPOSE_ACTS: usize = 16;

/// `xs` holds `xs.len() / t.row_len` activation rows; the result holds, for
/// each of them in order, `t.rows` outputs.
pub fn matmul(cx: Ctx, t: &TensorRef, xs: &[f32]) -> Vec<f32> {
    multiply(cx, t, &prepare(cx, t.ty, t.row_len, xs))
}

/// `matmul` of rows already made ready for `t` type (`prepare`).
pub fn multiply(cx: Ctx, t: &TensorRef, p: &Prepared) -> Vec<f32> {
    let (pool, store, k) = (cx.pool, cx.store, cx.kernels);
    debug_assert!(p.ty == t.ty && p.row_len == t.row_len, "prepared for another type");
    let acts = &p.acts;
    if acts.is_empty() {
        return Vec::new();
    }
    let batch = acts.len();
    let quantized = Act::rows(acts);
    let (w, row_bytes) = (store.bytes(t), t.row_bytes());
    // Laid out weight row by weight row, so each task owns a contiguous run.
    let tiled = p.packed(cx);
    let spills = tiled.is_some_and(|p| p.len() > crate::kernels::l2_bytes() / 2);
    // One activation, a decoding step: the rows of a task are one stream the
    // row kernels prefetch ahead in, and a fresh task starts cold, so a
    // decoding task takes four tiles' rows too.
    let per = if spills || batch == 1 { TILED_ROWS_PER_TASK } else { ROWS_PER_TASK };
    if let (Some(packed), Some((kind, rows))) = (&tiled, &quantized) {
        if serves(k, *kind, batch) {
            let x = Inputs { w, row_bytes, kind: *kind, acts: rows, packed };
            return by_acts(pool, k, &x, t.rows, per);
        }
    }
    let mut by_row = vec![0f32; t.rows * batch];
    pool.chunks(&mut by_row, per * batch, &|task, out| {
        if let (Some(packed), Some((kind, rows))) = (&tiled, &quantized) {
            let first = task * per * row_bytes;
            let w = &w[first..first + out.len() / batch * row_bytes];
            return k.rows(*kind, w, row_bytes, rows, packed, out);
        }
        // A tile of activations stays in cache while the rows of the task sweep
        // it, rather than every row sweeping the whole batch.
        for first in (0..batch).step_by(ACTS_PER_TILE) {
            let last = (first + ACTS_PER_TILE).min(batch);
            for (i, o) in out.chunks_exact_mut(batch).enumerate() {
                let r = task * per + i;
                let row = &w[r * row_bytes..(r + 1) * row_bytes];
                match &quantized {
                    // One activation, a decoding step: the row of the class
                    // kernel, which is faster than a batch of one and gives
                    // the same bits.
                    Some(_) if batch == 1 => o[0] = acts[0].dot(k, row),
                    Some((kind, rows)) => {
                        k.batch(*kind, row, &rows[first..last], &mut o[first..last])
                    }
                    None => o[first..last]
                        .iter_mut()
                        .zip(&acts[first..last])
                        .for_each(|(v, act)| *v = act.dot(k, row)),
                }
            }
        }
    });
    if batch == 1 {
        return by_row;
    }
    let mut out = vec![0f32; t.rows * batch];
    // Each task writes a run of activations whole, reading each weight
    // row run of them together rather than one value a row apart.
    pool.chunks(&mut out, TRANSPOSE_ACTS * t.rows, &|c, o| {
        let first = c * TRANSPOSE_ACTS;
        let n = o.len() / t.rows;
        for (r, col) in by_row.chunks_exact(batch).enumerate() {
            for (i, v) in col[first..first + n].iter().enumerate() {
                o[i * t.rows + r] = *v;
            }
        }
    });
    out
}
