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
//! The activation of a wave rows made ready for a weight type once: quantized
//! as the rows of that type multiply them and, where the class tiles them,
//! packed for the tiles on first use. Matmuls that read the same rows with
//! the same type (a layer queries, keys and values; a feed-forward gate
//! and up) share one, so the rows are quantized and packed once.

use super::{multiply, Ctx};
use crate::kernels::{pack, tile_from};
use crate::model::TensorRef;
use crate::pool::each;
use crate::quant::{Act, GgmlType};
use alloc::vec::Vec;
use core::cell::OnceCell;

pub struct Prepared {
    pub(super) ty: GgmlType,
    pub(super) row_len: usize,
    pub(super) acts: Vec<Act>,
    /// The rows packed for the tiles, made by the first matmul that tiles.
    packed: OnceCell<Option<Vec<i8>>>,
}

/// `xs` rows of `row_len` values, made ready for weights of `ty`.
pub fn prepare(cx: Ctx, ty: GgmlType, row_len: usize, xs: &[f32]) -> Prepared {
    let mut acts: Vec<Act> = xs.chunks_exact(row_len).map(|_| Act::F32(Vec::new())).collect();
    let quantize = |i: usize, a: &mut Act| {
        *a = Act::quantize_on(cx.kernels, ty, &xs[i * row_len..(i + 1) * row_len]);
    };
    // One row, a decoding step, is not worth handing out.
    match acts.as_mut_slice() {
        [] => {}
        [one] => quantize(0, one),
        many => each(cx.pool, many, &quantize),
    }
    Prepared { ty, row_len, acts, packed: OnceCell::new() }
}

impl Prepared {
    /// The rows packed for the tiles, when `cx` class tiles them and the
    /// batch is large enough; the same packing for every matmul sharing it.
    pub(super) fn packed(&self, cx: Ctx) -> Option<&Vec<i8>> {
        self.packed
            .get_or_init(|| match Act::rows(&self.acts) {
                Some((kind, rows))
                    if cx.kernels.tiled(kind) && self.acts.len() >= tile_from(kind) =>
                {
                    Some(pack(&rows, self.row_len))
                }
                _ => None,
            })
            .as_ref()
    }
}

/// Each of `ts` against `x`, rows made ready once for each weight type they
/// use: the queries, keys and values read the same normed rows.
pub(super) fn shared3(cx: Ctx, ts: [&TensorRef; 3], x: &[f32]) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    let mut ready: Vec<Prepared> = Vec::new();
    let mut one = |t: &TensorRef| {
        let at = match ready.iter().position(|p| p.ty == t.ty && p.row_len == t.row_len) {
            Some(at) => at,
            None => {
                ready.push(prepare(cx, t.ty, t.row_len, x));
                ready.len() - 1
            }
        };
        multiply(cx, t, &ready[at])
    };
    let q = one(ts[0]);
    let k = one(ts[1]);
    (q, k, one(ts[2]))
}
