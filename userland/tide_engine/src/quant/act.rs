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
//! An activation vector quantized once for every weight row it meets, in
//! the format that the dot product of weight type takes. It remembers the type,
//! so it can only ever meet rows of that type.

use super::f16::{f16_to_f32, f32_to_f16};
use super::{q8_0, q8_k, GgmlType};
use crate::kernels::{ActRow, BatchKind, Kernels};
use alloc::vec;
use alloc::vec::Vec;

pub enum Act {
    /// For Q8_0, Q4_0, Q5_0, Q5_1 and IQ4_NL weights: per-32 scales (the stored
    /// f16, widened) and values, and the type of the rows it meets.
    Q8_0 {
        ty: GgmlType,
        d: Vec<f32>,
        qs: Vec<i8>,
    },
    /// For K-quant weights: per-256 scales, values and per-16 sums, and
    /// the type of the rows it meets.
    Q8K {
        ty: GgmlType,
        d: Vec<f32>,
        qs: Vec<i8>,
        bsums: Vec<i16>,
    },
    /// For f16 weights: the values rounded to f16, as ggml rounds them.
    F16(Vec<f32>),
    F32(Vec<f32>),
}

impl Act {
    /// `x` in the form `ty` rows multiply; `x.len()` must be whole blocks.
    pub fn quantize(ty: GgmlType, x: &[f32]) -> Act {
        match ty {
            GgmlType::Q8_0 | GgmlType::Q4_0 | GgmlType::Q5_0 | GgmlType::Q5_1 | GgmlType::IQ4NL => {
                let (mut d, mut qs) = (vec![0f32; x.len() / q8_0::QK], vec![0i8; x.len()]);
                q8_0::quantize(x, &mut d, &mut qs);
                Act::Q8_0 { ty, d, qs }
            }
            GgmlType::Q2K | GgmlType::Q3K | GgmlType::Q4K | GgmlType::Q5K | GgmlType::Q6K => {
                let n = x.len() / q8_k::QK;
                let (mut d, mut qs, mut bsums) =
                    (vec![0f32; n], vec![0i8; x.len()], vec![0i16; n * 16]);
                q8_k::quantize(x, &mut d, &mut qs, &mut bsums);
                Act::Q8K { ty, d, qs, bsums }
            }
            GgmlType::F16 => Act::F16(x.iter().map(|v| f16_to_f32(f32_to_f16(*v))).collect()),
            GgmlType::F32 => Act::F32(x.to_vec()),
        }
    }

    /// `quantize`, its bits exactly, with the K-quants' Q8_K made on `k`
    /// class (`kernels::quantize`).
    pub fn quantize_on(k: &Kernels, ty: GgmlType, x: &[f32]) -> Act {
        match ty {
            GgmlType::Q2K | GgmlType::Q3K | GgmlType::Q4K | GgmlType::Q5K | GgmlType::Q6K => {
                let n = x.len() / q8_k::QK;
                let (mut d, mut qs, mut bsums) =
                    (vec![0f32; n], vec![0i8; x.len()], vec![0i16; n * 16]);
                crate::kernels::quantize::q8_k(k, x, &mut d, &mut qs, &mut bsums);
                Act::Q8K { ty, d, qs, bsums }
            }
            _ => Act::quantize(ty, x),
        }
    }

    /// A batch of activations as the batched kernels take them, when all
    /// are one quantized kind those kernels take; None otherwise, and each
    /// meets its rows one at a time.
    pub fn rows(acts: &[Act]) -> Option<(BatchKind, Vec<ActRow<'_>>)> {
        let kind = match acts.first()? {
            Act::Q8_0 { ty: GgmlType::Q8_0, .. } => BatchKind::Q8_0,
            Act::Q8_0 { ty: GgmlType::Q5_0, .. } => BatchKind::Q5_0,
            Act::Q8K { ty: GgmlType::Q4K, .. } => BatchKind::Q4K,
            Act::Q8K { ty: GgmlType::Q6K, .. } => BatchKind::Q6K,
            Act::Q8_0 { .. } | Act::Q8K { .. } | Act::F16(_) | Act::F32(_) => return None,
        };
        let rows = acts
            .iter()
            .map(|a| match a {
                Act::Q8_0 { d, qs, .. } => Some(ActRow { d, qs, bsums: &[] }),
                Act::Q8K { d, qs, bsums, .. } => Some(ActRow { d, qs, bsums }),
                Act::F16(_) | Act::F32(_) => None,
            })
            .collect::<Option<Vec<_>>>()?;
        Some((kind, rows))
    }

    pub fn len(&self) -> usize {
        match self {
            Act::Q8_0 { qs, .. } | Act::Q8K { qs, .. } => qs.len(),
            Act::F16(v) | Act::F32(v) => v.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
