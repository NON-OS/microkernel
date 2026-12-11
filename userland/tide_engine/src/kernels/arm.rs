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
//! What the NEON tables share for quantized rows: byte loads, and K-quant
//! blocks unpacked to sixteen vectors of 16 signed values in the order the
//! scalar unpackers give.

use core::arch::aarch64::*;

#[target_feature(enable = "neon")]
pub fn load(b: &[u8]) -> uint8x16_t {
    let b = &b[..16];
    // SAFETY: `b` is 16 readable bytes, and the load has no alignment rule.
    unsafe { vld1q_u8(b.as_ptr()) }
}

#[target_feature(enable = "neon")]
pub fn load_i8(a: &[i8]) -> int8x16_t {
    let a = &a[..16];
    // SAFETY: as `load`.
    unsafe { vld1q_s8(a.as_ptr()) }
}

/// The 256 values of a Q4_K block: vector 4c + k is chunk c low nibbles of
/// bytes 0..16 (k = 0) and 16..32 (k = 1), then its high nibbles (2, 3).
#[target_feature(enable = "neon")]
pub fn q4_k_values(w: &[u8]) -> [int8x16_t; 16] {
    let mask = vdupq_n_u8(0x0f);
    core::array::from_fn(|v| {
        let (c, k) = (v / 4, v % 4);
        let bytes = load(&w[16 + 32 * c + 16 * (k % 2)..]);
        let nibbles = if k < 2 { vandq_u8(bytes, mask) } else { vshrq_n_u8::<4>(bytes) };
        vreinterpretq_s8_u8(nibbles)
    })
}

/// The 32 values of a Q5_0 block, less 16: values 0..16, then 16..32.
#[target_feature(enable = "neon")]
pub fn q5_0_values(w: &[u8]) -> [int8x16_t; 2] {
    let nibbles = load(&w[6..]);
    let qh = u32::from_le_bytes([w[2], w[3], w[4], w[5]]);
    let bits: [u8; 8] = [1, 2, 4, 8, 16, 32, 64, 128];
    // SAFETY: `bits` is eight readable bytes.
    let bit = vcombine_u8(unsafe { vld1_u8(bits.as_ptr()) }, unsafe { vld1_u8(bits.as_ptr()) });
    let fifth = |half: u32| {
        let b = ((qh >> (16 * half)) & 0xffff) as u16;
        let bytes = vcombine_u8(vdup_n_u8(b as u8), vdup_n_u8((b >> 8) as u8));
        vandq_u8(vtstq_u8(bytes, bit), vdupq_n_u8(0x10))
    };
    let low = vorrq_u8(vandq_u8(nibbles, vdupq_n_u8(0x0f)), fifth(0));
    let high = vorrq_u8(vshrq_n_u8::<4>(nibbles), fifth(1));
    let bias = vdupq_n_s8(16);
    [vsubq_s8(vreinterpretq_s8_u8(low), bias), vsubq_s8(vreinterpretq_s8_u8(high), bias)]
}

/// The 256 values of a Q6_K block, less 32, vector g the values of scale g.
#[target_feature(enable = "neon")]
pub fn q6_k_values(w: &[u8]) -> [int8x16_t; 16] {
    let (mask, three, bias) = (vdupq_n_u8(0x0f), vdupq_n_u8(3), vdupq_n_s8(32));
    let mut out = [vdupq_n_s8(0); 16];
    for h in 0..2 {
        for j in 0..2 {
            let low = load(&w[64 * h + 16 * j..]);
            let next = load(&w[64 * h + 32 + 16 * j..]);
            let high = load(&w[128 + 32 * h + 16 * j..]);
            let top = |shift: u8| {
                vshlq_n_u8::<4>(vandq_u8(vshlq_u8(high, vdupq_n_s8(-(shift as i8))), three))
            };
            let parts = [
                vorrq_u8(vandq_u8(low, mask), top(0)),
                vorrq_u8(vandq_u8(next, mask), top(2)),
                vorrq_u8(vshrq_n_u8::<4>(low), top(4)),
                vorrq_u8(vshrq_n_u8::<4>(next), top(6)),
            ];
            for (k, p) in parts.into_iter().enumerate() {
                out[8 * h + 2 * k + j] = vsubq_s8(vreinterpretq_s8_u8(p), bias);
            }
        }
    }
    out
}
