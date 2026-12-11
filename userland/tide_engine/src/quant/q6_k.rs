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
//! Q6_K: 256 six-bit values in sixteen groups of 16, each with a signed
//! 8-bit scale under one f16 multiplier. The output and some value tensors
//! of the pinned Q4_K_M files.

use super::f16::f16_to_f32;

pub const QK: usize = 256;
pub const BLOCK: usize = 210;

/// The 256 values of the block, -32 to 31, in order.
pub fn unpack(w: &[u8]) -> [i8; QK] {
    let (ql, qh) = (&w[..128], &w[128..192]);
    let mut q = [0i8; QK];
    for h in 0..2 {
        let (ql, qh, out) = (&ql[64 * h..], &qh[32 * h..], &mut q[128 * h..]);
        for l in 0..32 {
            out[l] = ((ql[l] & 0xf) | ((qh[l] & 3) << 4)) as i8 - 32;
            out[l + 32] = ((ql[l + 32] & 0xf) | (((qh[l] >> 2) & 3) << 4)) as i8 - 32;
            out[l + 64] = ((ql[l] >> 4) | (((qh[l] >> 4) & 3) << 4)) as i8 - 32;
            out[l + 96] = ((ql[l + 32] >> 4) | (((qh[l] >> 6) & 3) << 4)) as i8 - 32;
        }
    }
    q
}

pub fn scales(w: &[u8]) -> impl Iterator<Item = i32> + '_ {
    w[192..208].iter().map(|s| *s as i8 as i32)
}

pub fn multiplier(w: &[u8]) -> f32 {
    f16_to_f32(u16::from_le_bytes([w[208], w[209]]))
}

/// The exact integer sum of one block against the values of a Q8_K block.
pub fn block_isum(w: &[u8], a: &[i8]) -> i32 {
    let q = unpack(w);
    scales(w)
        .enumerate()
        .map(|(g, s)| s * (0..16).map(|l| q[16 * g + l] as i32 * a[16 * g + l] as i32).sum::<i32>())
        .sum()
}

pub fn dot(row: &[u8], d: &[f32], qs: &[i8]) -> f32 {
    let mut acc = 0f32;
    for ((w, a), da) in row.chunks_exact(BLOCK).zip(qs.chunks_exact(QK)).zip(d) {
        acc += (multiplier(w) * da) * block_isum(w, a) as f32;
    }
    acc
}

pub fn dequantize(row: &[u8], out: &mut [f32]) {
    for (w, o) in row.chunks_exact(BLOCK).zip(out.chunks_exact_mut(QK)) {
        let d = multiplier(w);
        let sc: [i32; 16] = core::array::from_fn(|g| w[192 + g] as i8 as i32);
        for (i, (v, q)) in o.iter_mut().zip(unpack(w)).enumerate() {
            *v = d * sc[i / 16] as f32 * q as f32;
        }
    }
}
