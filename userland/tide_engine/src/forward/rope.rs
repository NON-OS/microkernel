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
//! Rotary position embedding, as ggml computes it. Qwen turns dimension i
//! of a head with dimension i + head_dim / 2 (the NeoX layout); Llama turns
//! dimension 2i with 2i + 1 (ggml normal layout). The angles are built as
//! ggml builds them, multiplying by the step each pair, and Llama 3 divides
//! the angle of each pair by its factor from the rope_freqs tensor of the model.

use crate::model::{RopeStyle, MAX_HEAD_DIM};

/// Turns every head of `x` to position `pos`.
pub fn rope(
    x: &mut [f32],
    head_dim: usize,
    pos: usize,
    base: f32,
    style: RopeStyle,
    factors: Option<&[f32]>,
) {
    let half = head_dim / 2;
    let step = libm::powf(base, -2.0 / head_dim as f32);
    let mut cs = [(0f32, 0f32); MAX_HEAD_DIM / 2];
    let mut theta = pos as f32;
    for (i, c) in cs.iter_mut().take(half).enumerate() {
        let t = factors.map_or(theta, |f| theta / f[i]);
        *c = (libm::cosf(t), libm::sinf(t));
        theta *= step;
    }
    let (stride, apart) = match style {
        RopeStyle::Neox => (1, half),
        RopeStyle::Normal => (2, 1),
    };
    for head in x.chunks_exact_mut(head_dim) {
        for (i, (cos, sin)) in cs.iter().take(half).enumerate() {
            let (j, k) = (i * stride, i * stride + apart);
            let (a, b) = (head[j], head[k]);
            head[j] = a * cos - b * sin;
            head[k] = a * sin + b * cos;
        }
    }
}
