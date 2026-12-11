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
//! Q8_0: blocks of 32 signed bytes sharing one f16 scale. The pinned small
//! Qwen3 files are Q8_0 throughout, and Q8_0 weights take Q8_0 activations.

use super::f16::{f16_to_f32, f32_to_f16};

pub const QK: usize = 32;
pub const BLOCK: usize = 34;

/// Quantizes `x` as the reference of ggml does: the scale is the block largest
/// magnitude over 127, stored as f16, and each value rounds half away from
/// zero. `d` receives the stored scale of each block, widened back to f32.
pub fn quantize(x: &[f32], d: &mut [f32], qs: &mut [i8]) {
    for ((xb, db), qb) in x.chunks_exact(QK).zip(d.iter_mut()).zip(qs.chunks_exact_mut(QK)) {
        let amax = xb.iter().fold(0f32, |m, v| m.max(libm::fabsf(*v)));
        let scale = amax / 127.0;
        let inv = if scale != 0.0 { 1.0 / scale } else { 0.0 };
        *db = f16_to_f32(f32_to_f16(scale));
        for (q, v) in qb.iter_mut().zip(xb) {
            *q = libm::roundf(v * inv) as i8;
        }
    }
}

/// The exact integer product of one weight block with one activation block.
pub fn block_isum(w: &[u8], a: &[i8]) -> i32 {
    w[2..BLOCK].iter().zip(a).map(|(q, a)| (*q as i8 as i32) * (*a as i32)).sum()
}

pub fn scale(w: &[u8]) -> f32 {
    f16_to_f32(u16::from_le_bytes([w[0], w[1]]))
}

/// The dot product of the row: one float term per block, added in block order.
pub fn dot(row: &[u8], d: &[f32], qs: &[i8]) -> f32 {
    let mut acc = 0f32;
    for ((w, da), a) in row.chunks_exact(BLOCK).zip(d).zip(qs.chunks_exact(QK)) {
        acc += block_isum(w, a) as f32 * (scale(w) * da);
    }
    acc
}

pub fn dequantize(row: &[u8], out: &mut [f32]) {
    for (w, o) in row.chunks_exact(BLOCK).zip(out.chunks_exact_mut(QK)) {
        let d = scale(w);
        for (v, q) in o.iter_mut().zip(&w[2..]) {
            *v = d * (*q as i8 as f32);
        }
    }
}
