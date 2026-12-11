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
//! The kernels of a class, as a table the forward pass calls through.

use super::batch::{ActRow, BatchKind};
use tide_abi::CpuClass;

/// A K-quant row against a Q8_K activation scales, values and group sums.
type KRow = fn(&[u8], &[f32], &[i8], &[i16]) -> f32;

/// A row against every activation of a batch.
type Batch = fn(&Kernels, BatchKind, &[u8], &[ActRow], &mut [f32]);

/// Sixteen rows, `row_bytes` apart, against a batch `tiles::pack` laid out.
type Rows16 = fn(BatchKind, &[u8], usize, &[ActRow], &[i8], &mut [f32]);

pub struct Kernels {
    pub class: CpuClass,
    pub(super) q8_0: fn(&[u8], &[f32], &[i8]) -> f32,
    pub(super) q5_0: fn(&[u8], &[f32], &[i8]) -> f32,
    pub(super) q4_k: KRow,
    pub(super) q6_k: KRow,
    pub(super) dot8: fn(&[f32], &[f32]) -> f32,
    pub(super) widen: fn(&[u16], &mut [f32]),
    pub(super) gate: fn(&[f32], &[f32], &mut [f32]),
    pub(super) batch: Batch,
    pub(super) tiles: Option<Rows16>,
}

impl Kernels {
    /// A Q8_0 row against a Q8_0 activation scales and values.
    pub fn q8_0(&self, row: &[u8], d: &[f32], qs: &[i8]) -> f32 {
        (self.q8_0)(row, d, qs)
    }

    /// A Q5_0 row against a Q8_0 activation scales and values.
    pub fn q5_0(&self, row: &[u8], d: &[f32], qs: &[i8]) -> f32 {
        (self.q5_0)(row, d, qs)
    }

    /// A Q4_K row against a Q8_K activation.
    pub fn q4_k(&self, row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
        (self.q4_k)(row, d, qs, bsums)
    }

    /// A Q6_K row against a Q8_K activation.
    pub fn q6_k(&self, row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
        (self.q6_k)(row, d, qs, bsums)
    }

    /// The f32 dot product of the attention: eight running sums, element i into
    /// sum i mod 8, multiply then add, then the sums added pairwise.
    pub fn dot8(&self, a: &[f32], b: &[f32]) -> f32 {
        (self.dot8)(a, b)
    }

    /// A row of `kind` against every activation in `acts`, one output each,
    /// each the bits the single kernel of the row gives that activation.
    pub fn batch(&self, kind: BatchKind, row: &[u8], acts: &[ActRow], out: &mut [f32]) {
        (self.batch)(self, kind, row, acts, out)
    }

    /// f16 values widened to f32, exactly, as many as `out` holds.
    pub fn widen(&self, h: &[u16], out: &mut [f32]) {
        (self.widen)(h, out)
    }

    /// The gate of SwiGLU, `(g / (1 + exp(-g))) * u`, the bits of `gate::gate`.
    pub fn gate(&self, g: &[f32], u: &[f32], out: &mut [f32]) {
        (self.gate)(g, u, out)
    }

    /// Whether this class multiplies `kind` sixteen rows at a time by tile
    /// products, which want the batch packed once (`tiles::pack`).
    pub fn tiled(&self, kind: BatchKind) -> bool {
        self.tiles.is_some() && super::tiles::tiled(kind)
    }

    /// `TILE_ROWS` rows of `kind`, `row_bytes` apart in `w`, against every
    /// activation; `out` holds the outputs of each row in turn. Tiled when the
    /// class tiles `kind` and `packed` is the batch `tiles::pack`, else
    /// each row through `batch`; the bits are the same either way.
    pub fn rows16(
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
        let len = acts.first().map_or(0, |a| a.qs.len());
        let whole = w.len() >= TILE_ROWS * row_bytes
            && out.len() >= TILE_ROWS * acts.len()
            && acts.iter().all(|a| a.qs.len() == len)
            && row_values(kind, row_bytes) == Some(len)
            && packed.len() == packed_len(acts.len(), len) + sums_len(acts, len);
        match self.tiles {
            Some(tiles) if whole && self.tiled(kind) && !acts.is_empty() => {
                tiles(kind, w, row_bytes, acts, packed, out)
            }
            _ => {
                let rows = w.chunks_exact(row_bytes).zip(out.chunks_exact_mut(acts.len().max(1)));
                for (row, o) in rows.take(TILE_ROWS) {
                    self.batch(kind, row, acts, &mut o[..acts.len()]);
                }
            }
        }
    }
}
