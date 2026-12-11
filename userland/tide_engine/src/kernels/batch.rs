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
//! A weight row against every activation of a wave at once. A batched
//! kernel unpacks each block once and meets every row with it, adding each
//! the block terms of the row in the order the single-row kernel adds them, so every
//! output has the bits a lone row would get.

/// One quantized activation row: per-block scales, values, and for Q8_K
/// the per-16 sums (empty for Q8_0).
#[derive(Clone, Copy)]
pub struct ActRow<'a> {
    pub d: &'a [f32],
    pub qs: &'a [i8],
    pub bsums: &'a [i16],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchKind {
    Q8_0,
    Q5_0,
    Q4K,
    Q6K,
}

/// The batched kernel of the scalar class: each row in turn.
pub fn one_by_one(
    k: &super::Kernels,
    kind: BatchKind,
    row: &[u8],
    acts: &[ActRow],
    out: &mut [f32],
) {
    for (o, a) in out.iter_mut().zip(acts) {
        *o = match kind {
            BatchKind::Q8_0 => k.q8_0(row, a.d, a.qs),
            BatchKind::Q5_0 => k.q5_0(row, a.d, a.qs),
            BatchKind::Q4K => k.q4_k(row, a.d, a.qs, a.bsums),
            BatchKind::Q6K => k.q6_k(row, a.d, a.qs, a.bsums),
        };
    }
}
