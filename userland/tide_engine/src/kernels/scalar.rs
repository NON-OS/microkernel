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
//! The scalar class: the reference every other class must equal.

use super::fold::{fold_q4_k, fold_q5_0, fold_q6_k, fold_q8_0, pairwise};
use super::Kernels;
use crate::quant::{f16_to_f32, q4_k, q5_0, q6_k, q8_0};
use tide_abi::CpuClass;

fn q8_0_row(row: &[u8], d: &[f32], qs: &[i8]) -> f32 {
    fold_q8_0!(row, d, qs, |w, a| q8_0::block_isum(w, a))
}

fn q5_0_row(row: &[u8], d: &[f32], qs: &[i8]) -> f32 {
    fold_q5_0!(row, d, qs, |w, a| q5_0::block_isum(w, a))
}

fn q4_k_row(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
    fold_q4_k!(row, d, qs, bsums, |w, a, s| q4_k::block_isums(w, a, s))
}

fn q6_k_row(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
    fold_q6_k!(row, d, qs, bsums, |w, a, _s| q6_k::block_isum(w, a))
}

/// Eight running sums, element i into sum i mod 8, each step one fused
/// multiply-add (`fused::fma`).
pub fn dot8(a: &[f32], b: &[f32]) -> f32 {
    let mut acc = [0f32; 8];
    for (i, (x, y)) in a.iter().zip(b).enumerate() {
        acc[i % 8] = super::fused::fma(*x, *y, acc[i % 8]);
    }
    pairwise(acc)
}

pub(super) fn widen(h: &[u16], out: &mut [f32]) {
    out.iter_mut().zip(h).for_each(|(o, h)| *o = f16_to_f32(*h));
}

pub static SCALAR: Kernels = Kernels {
    class: CpuClass::Scalar,
    q8_0: q8_0_row,
    q5_0: q5_0_row,
    q4_k: q4_k_row,
    q6_k: q6_k_row,
    k4: None,
    dot8,
    widen,
    gate: super::gate::gate,
    batch: super::batch::one_by_one,
    tiles: None,
    by_act: None,
};
