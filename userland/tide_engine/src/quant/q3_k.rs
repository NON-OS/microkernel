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
//! Q3_K: 256 values of three bits in sixteen sub-blocks of 16. 32 bytes of
//! high bits (value 32 t + l is bit t of byte l; a clear bit takes 4
//! away), 64 bytes of low two bits laid as those of Q2_K, twelve bytes of sixteen
//! 6-bit scales less 32, and an f16 multiplier. Rows meet Q8_K activations
//! and add their blocks as Q6_K rows do.

use super::f16::f16_to_f32;

pub const QK: usize = 256;
pub const BLOCK: usize = 110;

pub fn multiplier(w: &[u8]) -> f32 {
    f16_to_f32(u16::from_le_bytes([w[108], w[109]]))
}

/// The sixteen scales, -32 to 31: scale the low four bits of k are nibble k / 8
/// of byte k % 8, its high two bits are bits 2 (k / 4) of byte 8 + k % 4.
pub fn scales(w: &[u8]) -> [i8; 16] {
    let sc = &w[96..108];
    core::array::from_fn(|k| {
        let low = (sc[k % 8] >> (4 * (k / 8))) & 0xf;
        let high = (sc[8 + k % 4] >> (2 * (k / 4))) & 3;
        (low | high << 4) as i8 - 32
    })
}

/// The 256 values of the block, -4 to 3, in order.
pub fn unpack(w: &[u8]) -> [i8; QK] {
    let (hm, qs) = (&w[..32], &w[32..96]);
    let mut q = [0i8; QK];
    for c in 0..2 {
        for s in 0..4 {
            for l in 0..32 {
                let i = 128 * c + 32 * s + l;
                let low = ((qs[32 * c + l] >> (2 * s)) & 3) as i8;
                q[i] = low - if (hm[l] >> (i / 32)) & 1 == 0 { 4 } else { 0 };
            }
        }
    }
    q
}

/// The exact integer sum of one block against the values of a Q8_K block.
pub fn block_isum(w: &[u8], a: &[i8]) -> i32 {
    let q = unpack(w);
    scales(w)
        .iter()
        .enumerate()
        .map(|(k, sc)| {
            let p: i32 = (0..16).map(|l| q[16 * k + l] as i32 * a[16 * k + l] as i32).sum();
            *sc as i32 * p
        })
        .sum()
}

pub fn dequantize(row: &[u8], out: &mut [f32]) {
    for (w, o) in row.chunks_exact(BLOCK).zip(out.chunks_exact_mut(QK)) {
        let (d, sc) = (multiplier(w), scales(w));
        for (i, (v, q)) in o.iter_mut().zip(unpack(w)).enumerate() {
            *v = (d * sc[i / 16] as f32) * q as f32;
        }
    }
}
