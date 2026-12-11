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
//! The kernels of a class for many rows against a batch: whole tiles of sixteen
//! by the tile products of the class, the rest row by row.

use super::batch::{ActRow, BatchKind};
use super::by_act::ByAct;
use super::set::Kernels;

impl Kernels {
    /// `TILE_ROWS` rows of `kind`, `row_bytes` apart in `w`, against every
    /// activation; `out` holds the outputs of each row in turn (`rows` of the
    /// first sixteen rows).
    pub fn rows16(
        &self,
        kind: BatchKind,
        w: &[u8],
        row_bytes: usize,
        acts: &[ActRow],
        packed: &[i8],
        out: &mut [f32],
    ) {
        let n = out.len().min(super::tiles::TILE_ROWS * acts.len());
        self.rows(kind, w, row_bytes, acts, packed, &mut out[..n])
    }

    /// `out.len() / acts.len()` rows of `kind`, `row_bytes` apart in `w`,
    /// against every activation; `out` holds the outputs of each row in turn.
    /// Tiled when the rows are whole tiles, the class tiles `kind` and
    /// `packed` is the batch `tiles::pack`, else each row through `batch`;
    /// the bits are the same either way.
    pub fn rows(
        &self,
        kind: BatchKind,
        w: &[u8],
        row_bytes: usize,
        acts: &[ActRow],
        packed: &[i8],
        out: &mut [f32],
    ) {
        use super::tiles::{packed_len, row_values, TILE_ROWS};
        use super::tiles_sums::sums_len;
        let n = out.len().checked_div(acts.len()).unwrap_or(0);
        let len = acts.first().map_or(0, |a| a.qs.len());
        let whole = n > 0
            && n.is_multiple_of(TILE_ROWS)
            && w.len() >= n * row_bytes
            && out.len() == n * acts.len()
            && acts.iter().all(|a| a.qs.len() == len)
            && row_values(kind, row_bytes) == Some(len)
            && packed.len() == packed_len(acts.len(), len) + sums_len(acts, len);
        match self.tiles {
            Some(tiles) if whole && self.tiled(kind) => {
                tiles(kind, &w[..n * row_bytes], row_bytes, acts, packed, out)
            }
            _ => {
                let rows = w.chunks_exact(row_bytes).zip(out.chunks_exact_mut(acts.len().max(1)));
                for (row, o) in rows.take(n) {
                    self.batch(kind, row, acts, &mut o[..acts.len()]);
                }
            }
        }
    }

    /// Whether this class writes `kind` tiles straight into an
    /// activation-major output (`rows_by_act`): the K-quants, where it has
    /// such a store.
    pub fn writes_by_act(&self, kind: BatchKind) -> bool {
        self.by_act.is_some() && self.tiled(kind) && matches!(kind, BatchKind::Q4K | BatchKind::Q6K)
    }

    /// `rows` of `w.len() / row_bytes` rows, whole tiles, written into
    /// `out` as weight rows `first..` of every activation; false, with
    /// nothing written, where the class or the shapes do not allow it.
    ///
    /// # Safety
    ///
    /// No other call writing those weight rows of `out` may run at the
    /// same time.
    pub unsafe fn rows_by_act(
        &self,
        kind: BatchKind,
        (w, row_bytes): (&[u8], usize),
        acts: &[ActRow],
        packed: &[i8],
        (out, first): (&ByAct, usize),
    ) -> bool {
        use super::tiles::{packed_len, row_values, TILE_ROWS};
        use super::tiles_sums::sums_len;
        let n = w.len().checked_div(row_bytes).unwrap_or(0);
        let len = acts.first().map_or(0, |a| a.qs.len());
        let whole = n > 0
            && n.is_multiple_of(TILE_ROWS)
            && w.len() == n * row_bytes
            && out.batch() == acts.len()
            && first + n <= out.width()
            && acts.iter().all(|a| a.qs.len() == len)
            && row_values(kind, row_bytes) == Some(len)
            && packed.len() == packed_len(acts.len(), len) + sums_len(acts, len);
        match self.by_act {
            Some(f) if whole && self.writes_by_act(kind) => {
                f(kind, w, row_bytes, acts, packed, out, first)
            }
            _ => false,
        }
    }
}
