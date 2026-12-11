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
//! Where the VNNI tile kernels put the outputs of a tile: row by row, `batch`
//! per weight row, or straight into an activation-major output, each tile
//! turned so that the sixteen weight rows of an activation are one run.

use super::by_act::ByAct;
use super::tiles::TILE_ROWS as T;
use super::x86_amx_rows::{store, Acc};
use core::arch::x86_64::*;

pub(super) enum Out<'a, 'b> {
    /// Weight row by weight row, as `Kernels::rows` gives them.
    Rows(&'a mut [f32]),
    /// Activation by activation from weight row `.1`; built only by
    /// `rows_by_act`, whose caller promises those rows are those of this call.
    Acts(&'a ByAct<'b>, usize),
}

impl Out<'_, '_> {
    /// Asks for the lines tile `tile` of group `g` will be written to,
    /// so their fetch overlaps the products of the tile; rows need none.
    pub(super) fn warm(&self, (g, count): (usize, usize), tile: usize) {
        if let Out::Acts(out, first) = self {
            for j in 0..count {
                let line = out.at(T * g + j, *first + T * tile);
                // SAFETY: a prefetch reads nothing and cannot fault; `line`
                // is inside the output in any case.
                unsafe { _mm_prefetch::<_MM_HINT_ET0>(line.cast()) };
            }
        }
    }

    /// Tile `tile` sums for group `g` (`count` activations of `batch`).
    #[target_feature(enable = "avx512f")]
    pub(super) fn tile(
        &mut self,
        acc: &Acc,
        (g, count, batch): (usize, usize, usize),
        tile: usize,
    ) {
        match self {
            Out::Rows(out) => {
                store(acc, g, count, batch, &mut out[T * tile * batch..T * (tile + 1) * batch])
            }
            Out::Acts(out, first) => {
                let mut rows = [[0f32; T]; T];
                for (r, v) in rows.iter_mut().zip(acc) {
                    // SAFETY: `r` is sixteen writable f32; no alignment rule.
                    unsafe { _mm512_storeu_ps(r.as_mut_ptr(), *v) };
                }
                for j in 0..count {
                    // A plain loop: a closure here would not inherit the
                    // target features and is not inlined.
                    let mut col = [0f32; T];
                    for (c, r) in col.iter_mut().zip(&rows) {
                        *c = r[j];
                    }
                    // SAFETY: `Acts` is built only by `rows_by_act`, whose
                    // caller promises these weight rows are those of this call.
                    unsafe { out.put(T * g + j, *first + T * tile, &col) };
                }
            }
        }
    }
}
