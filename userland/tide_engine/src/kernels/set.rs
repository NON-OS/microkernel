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
use super::by_act::ByAct;
use tide_abi::CpuClass;

/// A K-quant row against a Q8_K activation scales, values and group sums.
type KRow = fn(&[u8], &[f32], &[i8], &[i16]) -> f32;

/// Four K-quant rows, `row_bytes` apart, against one Q8_K activation, into
/// `out[..4]`: Q4_K, then Q6_K.
type KRows4 = fn(&[u8], usize, &[f32], &[i8], &[i16], &mut [f32]);

/// A row against every activation of a batch.
type Batch = fn(&Kernels, BatchKind, &[u8], &[ActRow], &mut [f32]);

/// Whole tiles of sixteen rows, `row_bytes` apart, against a batch
/// `tiles::pack` laid out; `out` holds `out.len() / acts.len()` rows.
type Rows16 = fn(BatchKind, &[u8], usize, &[ActRow], &[i8], &mut [f32]);

/// Whole tiles of sixteen rows against a packed batch, written into an
/// activation-major output from weight row `first`; false when the class
/// does not write `kind` so, and then nothing is written.
type RowsByAct = fn(BatchKind, &[u8], usize, &[ActRow], &[i8], &ByAct, usize) -> bool;

pub struct Kernels {
    pub class: CpuClass,
    pub(super) q8_0: fn(&[u8], &[f32], &[i8]) -> f32,
    pub(super) q5_0: fn(&[u8], &[f32], &[i8]) -> f32,
    pub(super) q4_k: KRow,
    pub(super) q6_k: KRow,
    pub(super) k4: Option<[KRows4; 2]>,
    pub(super) dot8: fn(&[f32], &[f32]) -> f32,
    pub(super) widen: fn(&[u16], &mut [f32]),
    pub(super) gate: fn(&[f32], &[f32], &mut [f32]),
    pub(super) batch: Batch,
    pub(super) tiles: Option<Rows16>,
    pub(super) by_act: Option<RowsByAct>,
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

    /// Four Q4_K or Q6_K rows, `row_bytes` apart, against one Q8_K
    /// activation, into `out[..4]`, each the bits of its row alone; false
    /// when the class has no such kernel, and then nothing is written.
    pub fn k_rows4(
        &self,
        kind: BatchKind,
        (w, row_bytes): (&[u8], usize),
        act: (&[f32], &[i8], &[i16]),
        out: &mut [f32],
    ) -> bool {
        let f = match (kind, self.k4) {
            (BatchKind::Q4K, Some([f, _])) | (BatchKind::Q6K, Some([_, f])) => f,
            _ => return false,
        };
        f(w, row_bytes, act.0, act.1, act.2, out);
        true
    }

    /// A Q6_K row against a Q8_K activation.
    pub fn q6_k(&self, row: &[u8], d: &[f32], qs: &[i8], bsums: &[i16]) -> f32 {
        (self.q6_k)(row, d, qs, bsums)
    }

    /// The f32 dot product of the attention: eight running sums, element i into
    /// sum i mod 8, each step one fused multiply-add (`fused::fma`), then
    /// the sums added pairwise.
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
}
