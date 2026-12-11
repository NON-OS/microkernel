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
//! A matmul whose class writes its tiles straight into the activation-major
//! result (`Kernels::rows_by_act`): each task writes its weight rows into
//! every activation row, so no weight-row-major copy is made or turned.

use crate::kernels::{ActRow, BatchKind, ByAct, Kernels};
use crate::pool::{each, Pool};
use alloc::vec;
use alloc::vec::Vec;

/// What one multiply reads: the weights and their row size, the quantized
/// activations and their packed tiles.
pub(super) struct Inputs<'a> {
    pub(super) w: &'a [u8],
    pub(super) row_bytes: usize,
    pub(super) kind: BatchKind,
    pub(super) acts: &'a [ActRow<'a>],
    pub(super) packed: &'a [i8],
}

/// `rows` weight rows against `x.acts`, `per` rows a task; the result
/// activation by activation.
pub(super) fn by_acts(
    pool: &dyn Pool,
    k: &Kernels,
    x: &Inputs,
    rows: usize,
    per: usize,
) -> Vec<f32> {
    let batch = x.acts.len();
    // Not zeroed first: every value is written below, and zeroing 70 MB
    // for the widest output of the FFN cost 4.6% of a 2048-token prefill.
    let mut out: Vec<f32> = Vec::with_capacity(rows * batch);
    let to = ByAct::uninit(&mut out.spare_capacity_mut()[..rows * batch], batch);
    let mut tasks = vec![(); rows.div_ceil(per)];
    each(pool, &mut tasks, &|task, _| {
        let first = task * per;
        let n = per.min(rows - first);
        let w = &x.w[first * x.row_bytes..(first + n) * x.row_bytes];
        // SAFETY: each task index is handed to one worker, and task `task`
        // alone writes weight rows `first..first + n`.
        let done =
            unsafe { k.rows_by_act(x.kind, (w, x.row_bytes), x.acts, x.packed, (&to, first)) };
        if !done {
            // Rows that are not whole tiles: weight row by weight row,
            // then each activation run of them put in its row.
            let mut block = vec![0f32; n * batch];
            k.rows(x.kind, w, x.row_bytes, x.acts, x.packed, &mut block);
            for a in 0..batch {
                let run: Vec<f32> = (0..n).map(|r| block[r * batch + a]).collect();
                // SAFETY: as above, these weight rows are this task alone.
                unsafe { to.put(a, first, &run) };
            }
        }
    });
    // SAFETY: the tasks cover weight rows 0..rows, and each wrote its rows
    // of every activation: `rows_by_act` writes them all when it answers
    // true (tide_engine_proofs, tiles_by_act), and otherwise every
    // the run of the activation is put above. So all rows * batch values are written.
    unsafe { out.set_len(rows * batch) };
    out
}

/// Whether `by_acts` serves this multiply: more than one activation, and
/// a class that writes the tiles activation of this kind by activation.
pub(super) fn serves(k: &Kernels, kind: BatchKind, batch: usize) -> bool {
    batch > 1 && k.writes_by_act(kind)
}
