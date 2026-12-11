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
//! the Q4_0 of ggml for the cache: 32 values under one f16 scale, the value of
//! largest magnitude mapped to -8, each stored as a nibble offset by 8, the
//! first 16 in the low nibbles and the last 16 in the high ones.

use crate::quant::{f16_to_f32, f32_to_f16};

const BLOCK: usize = 32;
const BYTES: usize = 2 + BLOCK / 2;

pub fn encode(x: &[f32], out: &mut [u8]) {
    for (xb, ob) in x.chunks_exact(BLOCK).zip(out.chunks_exact_mut(BYTES)) {
        let (mut amax, mut max) = (0f32, 0f32);
        for v in xb {
            if libm::fabsf(*v) > amax {
                amax = libm::fabsf(*v);
                max = *v;
            }
        }
        let d = max / -8.0;
        let inv = if d != 0.0 { 1.0 / d } else { 0.0 };
        ob[..2].copy_from_slice(&f32_to_f16(d).to_le_bytes());
        let q = |v: f32| ((v * inv + 8.5) as i32).clamp(0, 15) as u8;
        for j in 0..BLOCK / 2 {
            ob[2 + j] = q(xb[j]) | (q(xb[j + BLOCK / 2]) << 4);
        }
    }
}

pub fn decode(src: &[u8], out: &mut [f32]) {
    for (ob, b) in out.chunks_exact_mut(BLOCK).zip(src.chunks_exact(BYTES)) {
        let d = f16_to_f32(u16::from_le_bytes([b[0], b[1]]));
        for j in 0..BLOCK / 2 {
            ob[j] = ((b[2 + j] & 0xf) as i32 - 8) as f32 * d;
            ob[j + BLOCK / 2] = ((b[2 + j] >> 4) as i32 - 8) as f32 * d;
        }
    }
}
