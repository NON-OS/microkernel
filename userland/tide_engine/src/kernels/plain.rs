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
//! The rows every class reads with one code: Q4_0, Q5_1, Q5_K and IQ4_NL,
//! which the stock K-quant files of llama.cpp keep for a few tensors. No class has
//! a vector kernel for them, so every class gives these bits, and each
//! the integer sums of block are exact and added in block order as the other
//! types' are.

use super::fold::{q4_k_step, q8_0_term};
use crate::quant::{iq4_nl, q4_0, q5_1, q5_k};

/// A Q4_0 row against a Q8_0 activation: one term per 32 values.
pub fn q4_0_row(row: &[u8], d: &[f32], qs: &[i8]) -> f32 {
    let mut acc = 0f32;
    for ((w, da), a) in row.chunks_exact(q4_0::BLOCK).zip(d).zip(qs.chunks_exact(q4_0::QK)) {
        acc += q8_0_term(q4_0::block_isum(w, a), q4_0::scale(w), *da);
    }
    acc
}

/// An IQ4_NL row against a Q8_0 activation: one term per 32 values, as
/// ggml_vec_dot_iq4_nl_q8_0 adds them.
pub fn iq4_nl_row(row: &[u8], d: &[f32], qs: &[i8]) -> f32 {
    let mut acc = 0f32;
    for ((w, da), a) in row.chunks_exact(iq4_nl::BLOCK).zip(d).zip(qs.chunks_exact(iq4_nl::QK)) {
        acc += q8_0_term(iq4_nl::block_isum(w, a), iq4_nl::scale(w), *da);
    }
    acc
}

/// One the term of Q5_1 block: the scaled sum, then the minimum times the
/// the scaled sum of activation.
#[inline(always)]
pub fn q5_1_term(isum: i32, asum: i32, dw: f32, mw: f32, da: f32) -> f32 {
    isum as f32 * (dw * da) + mw * (da * asum as f32)
}

/// A Q5_1 row against a Q8_0 activation.
pub fn q5_1_row(row: &[u8], d: &[f32], qs: &[i8]) -> f32 {
    let mut acc = 0f32;
    for ((w, da), a) in row.chunks_exact(q5_1::BLOCK).zip(d).zip(qs.chunks_exact(q5_1::QK)) {
        let ((isum, asum), (dw, mw)) = (q5_1::block_isums(w, a), q5_1::multipliers(w));
        acc += q5_1_term(isum, asum, dw, mw, *da);
    }
    acc
}

/// A Q5_K row against a Q8_K activation, its blocks added as Q4_K are.
pub fn q5_k_row(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
    let mut acc = 0f32;
    let blocks = row.chunks_exact(q5_k::BLOCK).zip(qs.chunks_exact(q5_k::QK));
    for (((w, a), s), da) in blocks.zip(bsums.chunks_exact(16)).zip(d) {
        let (isum, imin) = q5_k::block_isums(w, a, s);
        let (dw, mw) = q5_k::multipliers(w);
        q4_k_step(&mut acc, isum, imin, dw, mw, *da);
    }
    acc
}
