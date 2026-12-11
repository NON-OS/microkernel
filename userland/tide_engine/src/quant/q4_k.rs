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
//! Q4_K: 256 values in eight sub-blocks of 32, each with a 6-bit scale and
//! a 6-bit minimum under the two f16 multipliers of the block. Most tensors of
//! the pinned Q4_K_M files.

use super::f16::f16_to_f32;

pub const QK: usize = 256;
pub const BLOCK: usize = 144;

/// The eight scales of the block and eight minimums, unpacked from 12 bytes.
pub fn scales_mins(s: &[u8]) -> ([u8; 8], [u8; 8]) {
    let (mut sc, mut mn) = ([0u8; 8], [0u8; 8]);
    for j in 0..8 {
        if j < 4 {
            sc[j] = s[j] & 63;
            mn[j] = s[j + 4] & 63;
        } else {
            sc[j] = (s[j + 4] & 0xf) | ((s[j - 4] >> 6) << 4);
            mn[j] = (s[j + 4] >> 4) | ((s[j] >> 6) << 4);
        }
    }
    (sc, mn)
}

/// The 256 values of the block, 0 to 15, in order: each 64 is the low nibbles
/// of 32 bytes and then their high nibbles.
pub fn unpack(w: &[u8]) -> [u8; QK] {
    let mut q = [0u8; QK];
    for (c, bytes) in w[16..BLOCK].chunks_exact(32).enumerate() {
        for (l, b) in bytes.iter().enumerate() {
            q[64 * c + l] = b & 0xf;
            q[64 * c + 32 + l] = b >> 4;
        }
    }
    q
}

pub fn multipliers(w: &[u8]) -> (f32, f32) {
    (f16_to_f32(u16::from_le_bytes([w[0], w[1]])), f16_to_f32(u16::from_le_bytes([w[2], w[3]])))
}

/// The exact integer sums of one block against a Q8_K block: the scaled
/// products, and the minimums weighted by the group sums of the activation.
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

pub fn dot(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
    let mut acc = 0f32;
    let blocks = row.chunks_exact(BLOCK).zip(qs.chunks_exact(QK)).zip(bsums.chunks_exact(16));
    for (((w, a), s), da) in blocks.zip(d) {
        let (isum, imin) = block_isums(w, a, s);
        let (dw, mw) = multipliers(w);
        acc += (dw * da) * isum as f32;
        acc -= (mw * da) * imin as f32;
    }
    acc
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
