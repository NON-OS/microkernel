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
//! The AMX table K-quant tiles written activation by activation
//! (`Kernels::rows_by_act`): Q4_K every tile at once, Q6_K a tile at a time.

use super::batch::{ActRow, BatchKind};
use super::by_act::ByAct;
use super::tiles::TILE_ROWS as TILE;
use super::x86_amx_k;
use super::x86_amx_q6;
use super::x86_out::Out;

/// Whole tiles of Q4_K or Q6_K written activation by activation into
/// `out` from weight row `first`, a tile at a time; the rest refused.
/// `Kernels::rows_by_act` checked the lengths, and its caller promised
/// those weight rows of `out` are this call alone.
pub(super) fn rows_by_act(
    kind: BatchKind,
    w: &[u8],
    row_bytes: usize,
    acts: &[ActRow],
    packed: &[i8],
    out: &ByAct,
    first: usize,
) -> bool {
    if kind == BatchKind::Q4K {
        // SAFETY: as below: this table alone reaches it.
        unsafe { x86_amx_k::q4_k(w, row_bytes, acts, packed, Out::Acts(out, first)) };
        return true;
    }
    for (t, w) in w.chunks(TILE * row_bytes).enumerate() {
        let to = Out::Acts(out, first + TILE * t);
        // SAFETY: reached only through this table, which `kernels` hands
        // out only when the unit and AVX-512 are present and granted.
        unsafe {
            match kind {
                BatchKind::Q4K => x86_amx_k::q4_k(w, row_bytes, acts, packed, to),
                BatchKind::Q6K => x86_amx_q6::q6_k(w, row_bytes, acts, packed, to),
                _ => return false,
            }
        }
    }
    true
}
