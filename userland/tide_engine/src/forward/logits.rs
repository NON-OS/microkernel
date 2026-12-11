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
//! The final norm and output projection, for the rows that need logits.

use super::{matmul, rms_norm, Ctx};
use alloc::vec;
use alloc::vec::Vec;

/// Each hidden state in `h` through the final norm: the rows the output
/// projection, and the head of a drafter adapter, read.
pub fn normed(cx: Ctx, h: &[f32]) -> Vec<f32> {
    let (c, m) = (cx.cfg, cx.refs);
    let w = cx.store.f32s(&m.out_norm);
    let mut x = vec![0f32; h.len()];
    for (r, o) in h.chunks_exact(c.n_embd).zip(x.chunks_exact_mut(c.n_embd)) {
        rms_norm(r, &w, c.rms_eps, o);
    }
    x
}

/// One row of `n_vocab` logits for each hidden state in `h`.
pub fn logits(cx: Ctx, h: &[f32]) -> Vec<f32> {
    matmul(cx, &cx.refs.output, &normed(cx, h))
}
