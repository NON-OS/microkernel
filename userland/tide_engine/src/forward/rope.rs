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
//! Rotary position embedding in the NeoX layout Qwen and Llama use: within
//! each head, dimension i turns with dimension i + head_dim / 2. The angles
//! are built as ggml builds them, multiplying by the step each pair.

use crate::model::MAX_HEAD_DIM;

pub fn rope_neox(x: &mut [f32], head_dim: usize, pos: usize, base: f32) {
    let half = head_dim / 2;
    let step = libm::powf(base, -2.0 / head_dim as f32);
    let mut cs = [(0f32, 0f32); MAX_HEAD_DIM / 2];
    let mut theta = pos as f32;
    for c in cs.iter_mut().take(half) {
        *c = (libm::cosf(theta), libm::sinf(theta));
        theta *= step;
    }
    for head in x.chunks_exact_mut(head_dim) {
        for (i, (cos, sin)) in cs.iter().take(half).enumerate() {
            let (a, b) = (head[i], head[i + half]);
            head[i] = a * cos - b * sin;
            head[i + half] = a * sin + b * cos;
        }
    }
}
