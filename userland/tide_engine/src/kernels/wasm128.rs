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
//! The wasm simd128 class: the integer block sums of Q8_0, Q5_0, Q4_K and
//! Q6_K formed sixteen bytes at a time (`wasm128_sums`), exact as the
//! scalar sums are; every float step is the scalar code, so the class
//! gives the scalar bits.

use super::super::fold::{fold_q4_k, fold_q5_0, fold_q6_k, fold_q8_0};
use super::super::{scalar, Kernels};
use super::wasm128_sums::{q4_k_isums, q5_0_isum, q6_k_isum, q8_0_isum};
use tide_abi::CpuClass;

fn q8_0_row(row: &[u8], d: &[f32], qs: &[i8]) -> f32 {
    fold_q8_0!(row, d, qs, |w, a| q8_0_isum(w, a))
}

fn q5_0_row(row: &[u8], d: &[f32], qs: &[i8]) -> f32 {
    fold_q5_0!(row, d, qs, |w, a| q5_0_isum(w, a))
}

fn q4_k_row(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
    fold_q4_k!(row, d, qs, bsums, |w, a, s| q4_k_isums(w, a, s))
}

fn q6_k_row(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
    fold_q6_k!(row, d, qs, bsums, |w, a, _s| q6_k_isum(w, a))
}

pub static WASM128: Kernels = Kernels {
    class: CpuClass::Wasm128,
    q8_0: q8_0_row,
    q5_0: q5_0_row,
    q4_k: q4_k_row,
    q6_k: q6_k_row,
    dot8: scalar::dot8,
    widen: scalar::widen,
    gate: super::super::gate::gate,
    batch: super::super::batch::one_by_one,
    tiles: None,
    by_act: None,
};
