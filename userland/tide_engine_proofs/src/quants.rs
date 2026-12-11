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
//! Weight blocks as a quantizer writes them, for the tiny models and the
//! quant proofs.

use crate::rng::Rng;
use tide_engine::quant::f32_to_f16;

/// Q8_0 blocks for `x`, as a quantizer writes them.
pub fn q8_0(x: &[f32]) -> Vec<u8> {
    let mut out = Vec::new();
    for b in x.chunks(32) {
        let d = b.iter().fold(0f32, |m, v| m.max(v.abs())) / 127.0;
        out.extend_from_slice(&f32_to_f16(d).to_le_bytes());
        b.iter().for_each(|v| out.push((if d == 0.0 { 0.0 } else { v / d }).round() as i8 as u8));
    }
    out
}

/// K-quant blocks of random quants under small, finite multipliers.
/// Q5_0 blocks of five-bit values `v` (0..32, stored less 16) and scale
/// `d`, packed as the format lays them out.
pub fn q5_0(values: &[u8], d: f32) -> Vec<u8> {
    let mut out = Vec::new();
    for b in values.chunks(32) {
        out.extend_from_slice(&f32_to_f16(d).to_le_bytes());
        let qh = b.iter().enumerate().fold(0u32, |h, (j, v)| h | (((*v as u32) >> 4) << j));
        out.extend_from_slice(&qh.to_le_bytes());
        out.extend((0..16).map(|j| (b[j] & 15) | ((b[j + 16] & 15) << 4)));
    }
    out
}

pub fn k_blocks(rng: &mut Rng, n: usize, block: usize, d_at: &[usize]) -> Vec<u8> {
    let mut out = rng.bytes(n / 256 * block);
    for b in out.chunks_exact_mut(block) {
        for at in d_at {
            let d = f32_to_f16(0.0005 + 0.002 * (rng.f().abs()));
            b[*at..*at + 2].copy_from_slice(&d.to_le_bytes());
        }
    }
    out
}
