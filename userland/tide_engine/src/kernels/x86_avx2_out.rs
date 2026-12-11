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
//! Where the tile pass of AVX2 puts a register of eight weight rows' outputs
//! for one activation: row by row, `batch` per weight row, or straight
//! into an activation-major output, where the eight are already one run.

use super::batch::{ActRow, BatchKind};
use super::by_act::ByAct;
use super::x86_avx2_tile_pack::ROWS;
use core::arch::x86_64::*;

pub(super) enum Out<'a, 'b> {
    /// Weight row by weight row, as `Kernels::rows` gives them.
    Rows(&'a mut [f32]),
    /// Activation by activation from weight row `.1`; built only by
    /// `rows_by_act`, whose caller promises those rows are those of this call.
    Acts(&'a ByAct<'b>, usize),
}

impl Out<'_, '_> {
    /// Weight rows `first..first + 8` of activation `act` of `batch`.
    #[target_feature(enable = "avx")]
    pub(super) fn put(&mut self, first: usize, (act, batch): (usize, usize), v: __m256) {
        let mut lanes = [0f32; ROWS];
        // SAFETY: eight writable f32; no alignment rule.
        unsafe { _mm256_storeu_ps(lanes.as_mut_ptr(), v) };
        match self {
            Out::Rows(out) => {
                for (r, x) in lanes.iter().enumerate() {
                    out[(first + r) * batch + act] = *x;
                }
            }
            // SAFETY: `Acts` is built only by `rows_by_act`, whose caller
            // promises these weight rows are those of this call.
            Out::Acts(out, base) => unsafe { out.put(act, *base + first, &lanes) },
        }
    }
}

/// The whole tiles of the table written activation by activation into `out`
/// from weight row `first`: Q4_K, and Q6_K for more than one activation;
/// the rest refused. `Kernels::rows_by_act` checked the lengths, and its
/// caller promised those weight rows of `out` are this call alone.
pub(super) fn rows_by_act(
    kind: BatchKind,
    w: &[u8],
    row_bytes: usize,
    acts: &[ActRow],
    packed: &[i8],
    out: &ByAct,
    first: usize,
) -> bool {
    let to = Out::Acts(out, first);
    match kind {
        // SAFETY: reached only through the AVX2 and AVX-512BW tables, which
        // `kernels` hands out once CPUID shows AVX2 and F16C.
        BatchKind::Q4K => unsafe { super::x86_avx2_tile::q4_k(w, row_bytes, acts, packed, to) },
        // SAFETY: as Q4_K: those tables alone reach this.
        BatchKind::Q6K if acts.len() > 1 => unsafe {
            super::x86_avx2_tile_q6::q6_k(w, row_bytes, acts, packed, to)
        },
        _ => return false,
    }
    true
}
