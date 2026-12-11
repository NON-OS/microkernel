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
//! The SwiGLU feed-forward: the gate and up projections, the gate SiLU
//! times up, and the down projection.

use super::{matmul, multiply, prepare, Ctx};
use crate::model::TensorRef;
use alloc::vec;
use alloc::vec::Vec;

/// Gated values one worker takes at a time.
const SWIGLU_CHUNK: usize = 4096;

/// One SwiGLU feed-forward over every row of `x`.
pub fn swiglu(cx: Ctx, gate: &TensorRef, up: &TensorRef, down: &TensorRef, x: &[f32]) -> Vec<f32> {
    // The gate and up read the same rows: made ready once when they share a type.
    let (g, u) = if gate.ty == up.ty && gate.row_len == up.row_len {
        let p = prepare(cx, gate.ty, gate.row_len, x);
        (multiply(cx, gate, &p), multiply(cx, up, &p))
    } else {
        (matmul(cx, gate, x), matmul(cx, up, x))
    };
    let mut act = vec![0f32; g.len()];
    let gated = |c: usize, o: &mut [f32]| {
        let at = c * SWIGLU_CHUNK;
        cx.kernels.gate(&g[at..], &u[at..], o);
    };
    // One row, a decoding step, is not worth handing out.
    if g.len() == gate.rows {
        gated(0, &mut act[..]);
    } else {
        cx.pool.chunks(&mut act, SWIGLU_CHUNK, &gated);
    }
    matmul(cx, down, &act)
}
