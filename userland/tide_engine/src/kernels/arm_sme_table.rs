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
//! The table of the SME class: the dot-product kernels for rows one at a time,
//! the outer products of the streaming unit for sixteen rows (`arm_sme`),
//! each format folded by `arm_sme_rows` and `arm_sme_k`. The table
//! expansion brings `ActRow` and `BatchKind` into scope.

use super::arm_dot::dot;
use super::tiles::TILE_ROWS as TILE;

super::arm_table::arm_table!(SME, tide_abi::CpuClass::ArmSme, "neon,dotprod", dot, Some(rows));

/// Sixteen rows of `kind` against the packed batch; `Kernels::rows16`
/// checked the lengths and the kind.
fn rows16(
    kind: BatchKind,
    w: &[u8],
    row_bytes: usize,
    acts: &[ActRow],
    packed: &[i8],
    out: &mut [f32],
) {
    use super::{arm_sme_k, arm_sme_rows};
    match kind {
        BatchKind::Q8_0 => arm_sme_rows::q8_0(w, row_bytes, acts, packed, out),
        BatchKind::Q4K => arm_sme_k::q4_k(w, row_bytes, acts, packed, out),
        BatchKind::Q6K => arm_sme_k::q6_k(w, row_bytes, acts, packed, out),
        BatchKind::Q5_0 => {}
    }
}

/// Whole tiles of sixteen rows, one tile at a time through `rows16`.
fn rows(
    kind: BatchKind,
    w: &[u8],
    row_bytes: usize,
    acts: &[ActRow],
    packed: &[i8],
    out: &mut [f32],
) {
    let tiles = w.chunks(TILE * row_bytes).zip(out.chunks_mut(TILE * acts.len()));
    for (w, out) in tiles {
        rows16(kind, w, row_bytes, acts, packed, out);
    }
}
