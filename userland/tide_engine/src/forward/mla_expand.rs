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
//! The latent of every row expanded to the unturned K and the V of each
//! head. A whole `attn_kv_b` is one matmul. A split one takes V by matmul
//! from `attn_v_b`, and K from `attn_k_b`, whose rows run along K: each
//! row, read once for the batch, is added to every row of K, scaled by
//! its latent value, in latent order, so a row of the batch does not
//! depend on the rows beside it. The heads are spread over the pool.

use super::{matmul, Ctx};
use crate::model::{Expand, TensorRef};
use crate::quant::dequantize_row;
use alloc::vec;
use alloc::vec::Vec;

/// For each row then head, the unturned K (`nope` wide) and the V.
pub fn expand(cx: Ctx, kv_b: &Expand, latent: &[f32]) -> (Vec<f32>, Vec<f32>) {
    let c = cx.cfg;
    let (nope, hv, heads, rank) = (c.head_dim - c.n_rot, c.head_dim_v, c.n_head, c.kv_rank);
    match kv_b {
        Expand::Whole(w) => {
            let kv = matmul(cx, w, latent);
            let (mut k, mut v) = (Vec::new(), Vec::new());
            for e in kv.chunks_exact(nope + hv) {
                k.extend_from_slice(&e[..nope]);
                v.extend_from_slice(&e[nope..]);
            }
            (k, v)
        }
        Expand::Split { k, v } => (keys(cx, k, latent, heads, rank), matmul(cx, v, latent)),
    }
}

/// The unturned K of every row and head. One task per head computes the
/// head for every row into a head-major buffer; each element is summed by
/// one worker in latent order, so the pool never changes a bit.
fn keys(cx: Ctx, k_b: &TensorRef, latent: &[f32], heads: usize, rank: usize) -> Vec<f32> {
    let nope = k_b.row_len;
    let rows = latent.len() / rank;
    let (bytes, rb) = (cx.store.bytes(k_b), k_b.row_bytes());
    let mut by_head = vec![0f32; heads * rows * nope];
    cx.pool.chunks(&mut by_head, rows * nope, &|h, out| {
        let mut w = vec![0f32; nope];
        for r in 0..rank {
            let at = (h * rank + r) * rb;
            dequantize_row(k_b.ty, &bytes[at..at + rb], &mut w);
            for (i, o) in out.chunks_exact_mut(nope).enumerate() {
                let x = latent[i * rank + r];
                o.iter_mut().zip(&w).for_each(|(o, w)| *o += x * w);
            }
        }
    });
    let mut out = vec![0f32; rows * heads * nope];
    for (h, head) in by_head.chunks_exact(rows * nope).enumerate() {
        for (i, k) in head.chunks_exact(nope).enumerate() {
            out[(i * heads + h) * nope..(i * heads + h + 1) * nope].copy_from_slice(k);
        }
    }
    out
}
