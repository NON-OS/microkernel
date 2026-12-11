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
//! A decoding step routed experts in two parallel passes rather than
//! three per expert: every chosen expert gate and up rows at once, then
//! every down row at once. Each row is the same dot product of the same
//! quantized activation that `matmul` takes for one row, and the experts'
//! outputs are summed in the same order, so the bits are the same.

use super::Ctx;
use crate::kernels::TILE_ROWS;
use crate::model::TensorRef;
use crate::quant::Act;
use alloc::vec;
use alloc::vec::Vec;

/// Weight rows one worker takes at a time, as `matmul`.
const ROWS_PER_TASK: usize = TILE_ROWS;

/// The output of the experts of one row, `picks` its (expert, weight)s and
/// `mats` their [gate, up, down]; None when they are not all alike in
/// shape, for the general path to take.
pub(super) fn one_row(
    cx: Ctx,
    x: &[f32],
    picks: &[(usize, f32)],
    mats: &[[TensorRef; 3]],
) -> Option<Vec<f32>> {
    let [g0, u0, d0] = mats.first()?;
    let (inter, e) = (g0.rows, d0.rows);
    let alike = |m: &[TensorRef; 3]| {
        (m[0].ty, m[1].ty, m[2].ty) == (g0.ty, u0.ty, d0.ty)
            && (m[0].rows, m[1].rows, m[2].rows, m[2].row_len) == (inter, inter, e, inter)
    };
    if !mats.iter().all(alike) || u0.rows != inter || g0.row_len != x.len() {
        return None;
    }
    let ws: Vec<[&[u8]; 3]> =
        mats.iter().map(|m| m.each_ref().map(|t| cx.store.bytes(t))).collect();
    let (gate_act, up_act) = (Act::quantize(g0.ty, x), Act::quantize(u0.ty, x));
    let (k, n) = (cx.kernels, mats.len());
    // The gate rows of Expert j, then its up rows.
    let mut gu = vec![0f32; n * 2 * inter];
    cx.pool.chunks(&mut gu, ROWS_PER_TASK, &|task, out| {
        for (i, o) in out.iter_mut().enumerate() {
            let at = task * ROWS_PER_TASK + i;
            let (j, which, r) = (at / (2 * inter), at % (2 * inter) / inter, at % inter);
            let (act, t) = if which == 0 { (&gate_act, g0) } else { (&up_act, u0) };
            let rb = t.row_bytes();
            *o = act.dot(k, &ws[j][which][r * rb..(r + 1) * rb]);
        }
    });
    let acts: Vec<Act> = gu
        .chunks_exact(2 * inter)
        .map(|c| {
            let mut a = vec![0f32; inter];
            k.gate(&c[..inter], &c[inter..], &mut a);
            Act::quantize(d0.ty, &a)
        })
        .collect();
    let mut ys = vec![0f32; n * e];
    let rb = d0.row_bytes();
    cx.pool.chunks(&mut ys, ROWS_PER_TASK, &|task, out| {
        for (i, o) in out.iter_mut().enumerate() {
            let (j, r) = ((task * ROWS_PER_TASK + i) / e, (task * ROWS_PER_TASK + i) % e);
            *o = acts[j].dot(k, &ws[j][2][r * rb..(r + 1) * rb]);
        }
    });
    let mut out = vec![0f32; e];
    for ((_, w), y) in picks.iter().zip(ys.chunks_exact(e)) {
        out.iter_mut().zip(y).for_each(|(a, y)| *a += w * y);
    }
    Some(out)
}
