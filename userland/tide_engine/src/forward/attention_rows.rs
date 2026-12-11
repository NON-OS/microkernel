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
//! The attention of a wave in blocks of rows: each block decodes a session
//! keys and values once per cache head, up to the block furthest
//! position, and every row and query head of the block that reads that
//! head meets them there, all together (`kernels::attend::heads`): a block
//! of keys is met by every query that reaches it while it is in cache.
//! The head of each row is the same arithmetic in the same order as one taken
//! alone (attention::one), so the bits are the same; what goes is decoding
//! every key again for every query head, and reading every key again for
//! every query.

use alloc::vec;
use alloc::vec::Vec;

use super::{Ctx, Row};
use crate::kernels::attend::heads as heads_of;
use crate::kv::KvCache;
use crate::quant::{f16_to_f32, f32_to_f16};

/// Rows one task takes.
const ROWS: usize = 8;

pub(super) fn attend_rows(
    cx: Ctx,
    layer: usize,
    rows: &[Row],
    q: &[f32],
    kvs: &[KvCache],
) -> Vec<f32> {
    let c = cx.cfg;
    let (hd, hv, heads) = (c.head_dim, c.head_dim_v, c.n_head);
    let group = heads / c.n_head_kv;
    let per_row = heads * hv;
    let mut out = vec![0f32; rows.len() * per_row];
    cx.pool.chunks(&mut out, ROWS * per_row, &|task, o| {
        let first = task * ROWS;
        let mine = &rows[first..first + o.len() / per_row];
        let mut slots: Vec<usize> = mine.iter().map(|r| r.slot).collect();
        slots.sort_unstable();
        slots.dedup();
        for slot in slots {
            let kv = &kvs[slot];
            let n = mine.iter().filter(|r| r.slot == slot).map(|r| r.pos + 1).max().unwrap_or(0);
            let (mut ks, mut vs) = (vec![0f32; n * hd], vec![0f32; n * hv]);
            for g in 0..c.n_head_kv {
                for t in 0..n {
                    kv.key(cx.kernels, layer, t, g, &mut ks[t * hd..(t + 1) * hd]);
                    kv.value(cx.kernels, layer, t, g, &mut vs[t * hv..(t + 1) * hv]);
                }
                // Every query of the block that reads this head, rounded
                // through f16 as ggml rounds it, meets the keys together.
                let mut at = Vec::new();
                let (mut qs, mut upto) = (Vec::new(), Vec::new());
                for (r, row) in mine.iter().enumerate().filter(|(_, r)| r.slot == slot) {
                    for head in g * group..(g + 1) * group {
                        let i = (first + r) * heads + head;
                        qs.extend(
                            q[i * hd..(i + 1) * hd].iter().map(|v| f16_to_f32(f32_to_f16(*v))),
                        );
                        upto.push(row.pos + 1);
                        at.push(r * heads + head);
                    }
                }
                let mut got = vec![0f32; at.len() * hv];
                heads_of(cx.kernels, &qs, &ks, &vs, &upto, c.attn_scale, &mut got);
                for (j, a) in at.iter().enumerate() {
                    o[a * hv..(a + 1) * hv].copy_from_slice(&got[j * hv..(j + 1) * hv]);
                }
            }
        }
    });
    out
}
