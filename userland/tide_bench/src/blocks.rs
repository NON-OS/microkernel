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
//! Weight rows for timing kernels: bytes that read as blocks of a format,
//! every scale small and finite so no product overflows or turns NaN. What
//! the bytes say does not change what a kernel costs on them.

use tide_engine::quant::{f32_to_f16, GgmlType};

/// `values` weights of `ty` (a whole number of its blocks), from `seed`.
pub fn blocks(ty: GgmlType, values: usize, seed: u64) -> Vec<u8> {
    let (per, bytes) = ty.block();
    let mut s = seed;
    let mut next = || {
        s = tide_engine::sample::splitmix64(s);
        s
    };
    let mut m = vec![0u8; values / per * bytes];
    for chunk in m.chunks_mut(8) {
        let r = next().to_le_bytes();
        chunk.copy_from_slice(&r[..chunk.len()]);
    }
    let scale = f32_to_f16(0.001).to_le_bytes();
    let scale_at: &[usize] = match ty {
        GgmlType::Q8_0 => &[0],
        GgmlType::Q4K => &[0, 2],
        _ => &[208],
    };
    for block in m.chunks_exact_mut(bytes) {
        scale_at.iter().for_each(|at| block[*at..*at + 2].copy_from_slice(&scale));
    }
    m
}
