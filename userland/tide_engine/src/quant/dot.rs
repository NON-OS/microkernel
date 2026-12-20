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
//! One weight row against an activation, and a row widened to f32.

use super::f16::f16_to_f32;
use super::{iq4_nl, q2_k, q3_k, q4_0, q4_k, q5_0, q5_1, q5_k, q6_k, q8_0, Act, GgmlType};
use crate::kernels::{plain, plain_low, BatchKind, Kernels};

impl Act {
    /// The dot product of one row of the weight type this was quantized for.
    pub fn dot(&self, k: &Kernels, row: &[u8]) -> f32 {
        match self {
            Act::Q8_0 { ty: GgmlType::Q5_0, d, qs } => k.q5_0(row, d, qs),
            Act::Q8_0 { ty: GgmlType::Q4_0, d, qs } => plain::q4_0_row(row, d, qs),
            Act::Q8_0 { ty: GgmlType::Q5_1, d, qs } => plain::q5_1_row(row, d, qs),
            Act::Q8_0 { ty: GgmlType::IQ4NL, d, qs } => plain::iq4_nl_row(row, d, qs),
            Act::Q8_0 { d, qs, .. } => k.q8_0(row, d, qs),
            Act::Q8K { ty: GgmlType::Q4K, d, qs, bsums } => k.q4_k(row, d, qs, bsums),
            Act::Q8K { ty: GgmlType::Q5K, d, qs, bsums } => plain::q5_k_row(row, d, qs, bsums),
            Act::Q8K { ty: GgmlType::Q2K, d, qs, bsums } => plain_low::q2_k_row(row, d, qs, bsums),
            Act::Q8K { ty: GgmlType::Q3K, d, qs, .. } => plain_low::q3_k_row(row, d, qs),
            Act::Q8K { d, qs, bsums, .. } => k.q6_k(row, d, qs, bsums),
            Act::F16(x) => {
                let w = row.chunks_exact(2).map(|b| f16_to_f32(u16::from_le_bytes([b[0], b[1]])));
                sum_f64(w.zip(x))
            }
            Act::F32(x) => {
                let w = row.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]));
                sum_f64(w.zip(x))
            }
        }
    }
}

impl Act {
    /// The dot products of consecutive rows `row_bytes` long in `w`, one into
    /// each of `out`, each the bits `dot` gives its row: Q4_K and Q6_K rows
    /// four at a time where the class has a kernel for that.
    pub fn dot_rows(&self, k: &Kernels, w: &[u8], row_bytes: usize, out: &mut [f32]) {
        let mut done = 0;
        let kind = match self {
            Act::Q8K { ty: GgmlType::Q4K, .. } => Some(BatchKind::Q4K),
            Act::Q8K { ty: GgmlType::Q6K, .. } => Some(BatchKind::Q6K),
            _ => None,
        };
        if let (Some(kind), Act::Q8K { d, qs, bsums, .. }) = (kind, self) {
            while done + 4 <= out.len() {
                let rows = (&w[done * row_bytes..(done + 4) * row_bytes], row_bytes);
                if !k.k_rows4(kind, rows, (d, qs, bsums), &mut out[done..done + 4]) {
                    break;
                }
                done += 4;
            }
        }
        for (r, o) in out.iter_mut().enumerate().skip(done) {
            *o = self.dot(k, &w[r * row_bytes..(r + 1) * row_bytes]);
        }
    }
}

/// Float rows sum their products in f64 in index order, as ggml f16 dot
/// does, and round once.
fn sum_f64<'a>(pairs: impl Iterator<Item = (f32, &'a f32)>) -> f32 {
    pairs.fold(0f64, |s, (w, x)| s + (w * x) as f64) as f32
}

pub fn dequantize_row(ty: GgmlType, row: &[u8], out: &mut [f32]) {
    match ty {
        GgmlType::Q8_0 => q8_0::dequantize(row, out),
        GgmlType::Q4_0 => q4_0::dequantize(row, out),
        GgmlType::Q5_0 => q5_0::dequantize(row, out),
        GgmlType::Q5_1 => q5_1::dequantize(row, out),
        GgmlType::Q2K => q2_k::dequantize(row, out),
        GgmlType::Q3K => q3_k::dequantize(row, out),
        GgmlType::Q4K => q4_k::dequantize(row, out),
        GgmlType::Q5K => q5_k::dequantize(row, out),
        GgmlType::Q6K => q6_k::dequantize(row, out),
        GgmlType::IQ4NL => iq4_nl::dequantize(row, out),
        GgmlType::F16 => {
            for (o, b) in out.iter_mut().zip(row.chunks_exact(2)) {
                *o = f16_to_f32(u16::from_le_bytes([b[0], b[1]]));
            }
        }
        GgmlType::F32 => {
            for (o, b) in out.iter_mut().zip(row.chunks_exact(4)) {
                *o = f32::from_le_bytes([b[0], b[1], b[2], b[3]]);
            }
        }
    }
}
