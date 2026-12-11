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
//! Rotary position embedding: pairs of the dimensions of a head turned by an
//! angle that grows with the position and shrinks along the pairs. Qwen
//! pairs dimension i with i + dims / 2 (the NeoX layout); Llama and
//! DeepSeek pair 2i with 2i + 1. Llama 3 divides the angle of each pair by a
//! factor its file holds, and YaRN stretches the angles (`model::rotary`).
//! Only the first `dims` dimensions turn of a head.

use crate::model::{rotary_angle, Config, RopeStyle, Yarn, MAX_HEAD_DIM};

/// How a model turns its heads.
#[derive(Clone, Copy)]
pub struct Turn<'a> {
    pub base: f32,
    pub style: RopeStyle,
    pub factors: Option<&'a [f32]>,
    pub yarn: Option<Yarn>,
}

impl<'a> Turn<'a> {
    pub fn of(c: &Config, factors: Option<&'a [f32]>) -> Turn<'a> {
        Turn { base: c.rope_base, style: c.rope, factors, yarn: c.yarn }
    }

    /// Turns the first `dims` dimensions of each `head`-wide head of `x`
    /// for position `pos`.
    pub fn apply(&self, x: &mut [f32], head: usize, dims: usize, pos: usize) {
        let half = dims / 2;
        let step = libm::powf(self.base, -2.0 / dims as f32);
        let mut cs = [(0f32, 0f32); MAX_HEAD_DIM / 2];
        let mut theta = pos as f32;
        for (i, c) in cs.iter_mut().take(half).enumerate() {
            let t = self.factors.map_or(theta, |f| theta / f[i]);
            *c = match &self.yarn {
                None => (libm::cosf(t), libm::sinf(t)),
                Some(y) => {
                    let (a, m) = rotary_angle(y, t, i);
                    (libm::cosf(a) * m, libm::sinf(a) * m)
                }
            };
            theta *= step;
        }
        let (stride, apart) = match self.style {
            RopeStyle::Neox => (1, half),
            RopeStyle::Normal => (2, 1),
        };
        for h in x.chunks_exact_mut(head) {
            for (i, (cos, sin)) in cs.iter().take(half).enumerate() {
                let (j, k) = (i * stride, i * stride + apart);
                let (a, b) = (h[j], h[k]);
                h[j] = a * cos - b * sin;
                h[k] = a * sin + b * cos;
            }
        }
    }
}
