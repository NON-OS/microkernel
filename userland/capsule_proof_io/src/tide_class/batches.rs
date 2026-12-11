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

//! The batches the Tide class check holds SME to dot on: two tiles of
//! weight rows of one format, from a fixed seed with small finite scales,
//! against sixteen activations, and the two classes' products compared bit
//! for bit.

use alloc::vec;
use alloc::vec::Vec;

use tide_abi::CpuClass;
use tide_engine::kernels::{self, pack, TILE_ROWS};
use tide_engine::quant::{f32_to_f16, Act, GgmlType};
use tide_engine::sample::splitmix64;

const COLS: usize = 256;
const ROWS: usize = 2 * TILE_ROWS;
const WAVE: usize = 16;

/// `ROWS` rows of `ty` blocks from `seed`, every scale small and finite.
fn blocks(ty: GgmlType, seed: u64) -> Vec<u8> {
    let (per, bytes) = ty.block();
    let mut s = seed;
    let mut m = vec![0u8; ROWS * COLS / per * bytes];
    for chunk in m.chunks_mut(8) {
        s = splitmix64(s);
        chunk.copy_from_slice(&s.to_le_bytes()[..chunk.len()]);
    }
    let scale = f32_to_f16(0.001).to_le_bytes();
    let at: &[usize] = match ty {
        GgmlType::Q8_0 => &[0],
        GgmlType::Q4K => &[0, 2],
        _ => &[208],
    };
    for block in m.chunks_exact_mut(bytes) {
        at.iter().for_each(|a| block[*a..*a + 2].copy_from_slice(&scale));
    }
    m
}

/// Whether the tiled products of the SME class equal those of the dot-product class,
/// bit for bit, on one batch of `ty`.
pub fn same(ty: GgmlType) -> bool {
    let (Some(dot), Some(sme)) =
        (kernels::kernels(CpuClass::ArmDot), kernels::kernels(CpuClass::ArmSme))
    else {
        return false;
    };
    let m = blocks(ty, 7);
    let acts: Vec<Act> = (0..WAVE)
        .map(|a| {
            let x: Vec<f32> =
                (0..COLS).map(|i| ((i * 37 + a * 11) % 101) as f32 / 25.0 - 2.0).collect();
            Act::quantize(ty, &x)
        })
        .collect();
    let Some((kind, rows)) = Act::rows(&acts) else { return false };
    let packed = pack(&rows, COLS);
    let row_bytes = m.len() / ROWS;
    let (mut a, mut b) = (vec![0f32; ROWS * WAVE], vec![0f32; ROWS * WAVE]);
    dot.rows(kind, &m, row_bytes, &rows, &packed, &mut a);
    sme.rows(kind, &m, row_bytes, &rows, &packed, &mut b);
    a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()) && a.iter().any(|x| *x != 0.0)
}
