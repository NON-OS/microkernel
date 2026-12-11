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
//! Q5_0 blocks as a quantizer writes them, for the proofs of the engine.

use tide_engine::quant::f32_to_f16;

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
