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
//! Q5_1 weights: blocks of 32 values, an f16 scale and an f16 minimum, the
//! values' fifth bits in a u32 (bit j for value j), then their low four
//! bits as Q5_0 lays them; a value is its five bits times the scale plus
//! the minimum. Rows meet Q8_0 activations: the term of a block is its exact
//! integer sum under the two scales, and the minimum under the activation
//! scale times the exact sum of the activation.

use super::f16::f16_to_f32;

pub const QK: usize = 32;
pub const BLOCK: usize = 24;

/// The 32 values of a block, 0 to 31, in order.
pub fn unpack(w: &[u8]) -> [u8; QK] {
    let qh = u32::from_le_bytes([w[4], w[5], w[6], w[7]]);
    let mut q = [0u8; QK];
    for (j, b) in w[8..BLOCK].iter().enumerate() {
        let high = |k: usize| (((qh >> k) & 1) << 4) as u8;
        q[j] = (b & 0x0f) | high(j);
        q[j + 16] = (b >> 4) | high(j + 16);
    }
    q
}

/// The block sum against `a`, and `a` sum, both exact.
pub fn block_isums(w: &[u8], a: &[i8]) -> (i32, i32) {
    let q = unpack(w);
    let isum = q.iter().zip(a).map(|(q, a)| *q as i32 * *a as i32).sum();
    (isum, a.iter().map(|a| *a as i32).sum())
}

/// The block scale and minimum.
pub fn multipliers(w: &[u8]) -> (f32, f32) {
    (f16_to_f32(u16::from_le_bytes([w[0], w[1]])), f16_to_f32(u16::from_le_bytes([w[2], w[3]])))
}

pub fn dequantize(row: &[u8], out: &mut [f32]) {
    for (w, o) in row.chunks_exact(BLOCK).zip(out.chunks_exact_mut(QK)) {
        let (d, m) = multipliers(w);
        o.iter_mut().zip(unpack(w)).for_each(|(v, q)| *v = d * q as f32 + m);
    }
}
