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
//! Q2_K: 256 values of two bits in sixteen sub-blocks of 16, each with a
//! 4-bit scale (low nibble) and a 4-bit minimum (high nibble) in the first
//! 16 bytes, then 64 bytes of values (value 128 c + 32 s + l is bits 2 s of
//! byte 32 c + l), then f16 multipliers for the scales and the minimums.
//! Rows meet Q8_K activations and add their blocks as Q4_K rows do.

use super::f16::f16_to_f32;

pub const QK: usize = 256;
pub const BLOCK: usize = 84;

/// The scales' multiplier and the minimums'.
pub fn multipliers(w: &[u8]) -> (f32, f32) {
    let half = |at: usize| f16_to_f32(u16::from_le_bytes([w[at], w[at + 1]]));
    (half(80), half(82))
}

/// The 256 values of the block, 0 to 3, in order.
pub fn unpack(w: &[u8]) -> [u8; QK] {
    let qs = &w[16..80];
    let mut q = [0u8; QK];
    for c in 0..2 {
        for s in 0..4 {
            for l in 0..32 {
                q[128 * c + 32 * s + l] = (qs[32 * c + l] >> (2 * s)) & 3;
            }
        }
    }
    q
}

/// The exact integer sums of one block against a Q8_K block: each
/// sub-block products times its scale, and each per-16 activation sum
/// times its minimum.
pub fn block_isums(w: &[u8], a: &[i8], bsums: &[i16]) -> (i32, i32) {
    let q = unpack(w);
    let mut isum = 0i32;
    for (j, sc) in w[..16].iter().enumerate() {
        let p: i32 = (0..16).map(|l| q[16 * j + l] as i32 * a[16 * j + l] as i32).sum();
        isum += (sc & 0xf) as i32 * p;
    }
    let imin = w[..16].iter().zip(bsums).map(|(sc, s)| (sc >> 4) as i32 * *s as i32).sum();
    (isum, imin)
}

pub fn dequantize(row: &[u8], out: &mut [f32]) {
    for (w, o) in row.chunks_exact(BLOCK).zip(out.chunks_exact_mut(QK)) {
        let (d, m) = multipliers(w);
        for (i, (v, q)) in o.iter_mut().zip(unpack(w)).enumerate() {
            let sc = w[i / 16];
            *v = (d * (sc & 0xf) as f32) * q as f32 - m * (sc >> 4) as f32;
        }
    }
}
