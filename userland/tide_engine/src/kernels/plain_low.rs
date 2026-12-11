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
//! The rows of the low-bit K-quants every class reads with one code: Q2_K
//! and Q3_K, which the low-bit mixes of the largest models use for their
//! experts. The integer sums of each block are exact and added in block order
//! as the other types' are, so every class gives these bits.

use super::fold::{q4_k_step, q6_k_step};
use crate::quant::{q2_k, q3_k};

/// A Q2_K row against a Q8_K activation, its blocks added as Q4_K are:
/// the scaled sum, then the minimums taken away.
pub fn q2_k_row(row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
    let mut acc = 0f32;
    let blocks = row.chunks_exact(q2_k::BLOCK).zip(qs.chunks_exact(q2_k::QK));
    for (((w, a), s), da) in blocks.zip(bsums.chunks_exact(16)).zip(d) {
        let (isum, imin) = q2_k::block_isums(w, a, s);
        let (dw, mw) = q2_k::multipliers(w);
        q4_k_step(&mut acc, isum, imin, dw, mw, *da);
    }
    acc
}

/// A Q3_K row against a Q8_K activation, its blocks added as Q6_K are.
pub fn q3_k_row(row: &[u8], d: &[f32], qs: &[i8]) -> f32 {
    let mut acc = 0f32;
    let blocks = row.chunks_exact(q3_k::BLOCK).zip(qs.chunks_exact(q3_k::QK));
    for ((w, a), da) in blocks.zip(d) {
        q6_k_step(&mut acc, q3_k::block_isum(w, a), q3_k::multiplier(w), *da);
    }
    acc
}
