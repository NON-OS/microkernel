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
//! Q5_K: The 256 values of Q4_K with a fifth bit each. Two f16 multipliers,
//! the twelve bytes of eight 6-bit scales and minimums as Q4_K packs them,
//! 32 bytes of fifth bits (bit s of byte l for value 32 s + l), then the
//! low four bits as Q4_K lays them. Rows meet Q8_K activations and add
//! their blocks as Q4_K rows do.

use super::q4_k::scales_mins;

pub const QK: usize = 256;
pub const BLOCK: usize = 176;

pub use super::q4_k::multipliers;

/// The 256 values of the block, 0 to 31, in order.
pub fn unpack(w: &[u8]) -> [u8; QK] {
    let (qh, ql) = (&w[16..48], &w[48..BLOCK]);
    let mut q = [0u8; QK];
    for (c, bytes) in ql.chunks_exact(32).enumerate() {
        for (l, b) in bytes.iter().enumerate() {
            let high = |s: usize| ((qh[l] >> s) & 1) << 4;
            q[64 * c + l] = (b & 0xf) | high(2 * c);
            q[64 * c + 32 + l] = (b >> 4) | high(2 * c + 1);
        }
    }
    q
}

/// The exact integer sums of one block against a Q8_K block, as those of Q4_K.
pub fn block_isums(w: &[u8], a: &[i8], bsums: &[i16]) -> (i32, i32) {
    let (sc, mn) = scales_mins(&w[4..16]);
    let q = unpack(w);
    let mut isum = 0i32;
    for s in 0..8 {
        let p: i32 = (0..32).map(|l| q[32 * s + l] as i32 * a[32 * s + l] as i32).sum();
        isum += sc[s] as i32 * p;
    }
    let imin = (0..16).map(|g| bsums[g] as i32 * mn[g / 2] as i32).sum();
    (isum, imin)
}

pub fn dequantize(row: &[u8], out: &mut [f32]) {
    for (w, o) in row.chunks_exact(BLOCK).zip(out.chunks_exact_mut(QK)) {
        let (sc, mn) = scales_mins(&w[4..16]);
        let (d, m) = multipliers(w);
        for (i, (v, q)) in o.iter_mut().zip(unpack(w)).enumerate() {
            *v = d * sc[i / 32] as f32 * q as f32 - m * mn[i / 32] as f32;
        }
    }
}
