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
//! IQ4_NL weights: blocks of 32 values, an f16 scale, then four bits per
//! value, value j in the low nibble of byte j and value j + 16 in its high
//! nibble, as Q4_0 lays them out; a value is the nibble looked up in a
//! fixed table of 16 levels spaced more finely near zero (ggml
//! kvalues_iq4nl). A plain K-quant file keeps tensors whose rows are not
//! whole 256-value blocks in it. Rows meet Q8_0 activations.

use super::f16::f16_to_f32;

pub const QK: usize = 32;
pub const BLOCK: usize = 18;

/// The 16 levels a nibble names.
pub const LEVELS: [i8; 16] =
    [-127, -104, -83, -65, -49, -35, -22, -10, 1, 13, 25, 38, 53, 69, 89, 113];

/// The 32 values of a block, in order.
pub fn unpack(w: &[u8]) -> [i8; QK] {
    let mut q = [0i8; QK];
    for (j, b) in w[2..BLOCK].iter().enumerate() {
        q[j] = LEVELS[usize::from(b & 0x0f)];
        q[j + 16] = LEVELS[usize::from(b >> 4)];
    }
    q
}

pub fn block_isum(w: &[u8], a: &[i8]) -> i32 {
    unpack(w).iter().zip(a).map(|(q, a)| *q as i32 * *a as i32).sum()
}

pub fn scale(w: &[u8]) -> f32 {
    f16_to_f32(u16::from_le_bytes([w[0], w[1]]))
}

pub fn dequantize(row: &[u8], out: &mut [f32]) {
    for (w, o) in row.chunks_exact(BLOCK).zip(out.chunks_exact_mut(QK)) {
        let d = scale(w);
        o.iter_mut().zip(unpack(w)).for_each(|(v, q)| *v = d * q as f32);
    }
}
