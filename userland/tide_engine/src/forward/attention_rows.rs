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
//! The attention of a wave in blocks of rows. The keys and values of each
//! session are decoded once for the wave, every cache head up to the
//! furthest position a row of it reaches, the positions spread over the
//! pool: a block decoding them again for itself did the same work once for
//! each block, which on a prompt of 2048 tokens is 256 times over. In a
//! block every row and query head that reads a cache head meets its keys
//! up to the block furthest position, all together
//! (`kernels::attend::heads`): a block of keys is met by every query that
//! reaches it while it is in cache.
//! The head of each row is the same arithmetic in the same order as one taken
//! alone (attention::one), so the bits are the same; what goes is decoding
//! every key again for every query head, and reading every key again for
//! every query.

use alloc::vec;
use alloc::vec::Vec;

use super::attention::zeroed;
use super::{Ctx, Row};
use crate::kernels::attend::heads as heads_of;
use crate::kv::KvCache;
use crate::quant::{f16_to_f32, f32_to_f16};
use crate::tide::IoError;

/// Rows one task takes.
const ROWS: usize = 8;

pub(super) fn attend_rows(
    cx: Ctx,
    layer: usize,
    rows: &[Row],
    q: &[f32],
    kvs: &[KvCache],
) -> Result<Vec<f32>, IoError> {
    let c = cx.cfg;
    let ((kv_heads, hd, hv), heads) = (c.cache(), c.n_head);
    let group = heads / kv_heads;
    let per_row = heads * hv;
    let decoded: Vec<Decoded> = sessions(rows)
        .into_iter()
        .map(|(slot, n)| decode(cx, layer, &kvs[slot], slot, n).ok_or(IoError::Memory))
        .collect::<Result<_, _>>()?;
    let mut out = vec![0f32; rows.len() * per_row];
    cx.pool.chunks(&mut out, ROWS * per_row, &|task, o| {
        let first = task * ROWS;
        let mine = &rows[first..first + o.len() / per_row];
        for d in decoded.iter().filter(|d| mine.iter().any(|r| r.slot == d.slot)) {
            let slot = d.slot;
            let n = mine.iter().filter(|r| r.slot == slot).map(|r| r.pos + 1).max().unwrap_or(0);
            for g in 0..kv_heads {
                let ks = &d.keys[g * d.n * hd..][..n * hd];
                let vs = &d.values[g * d.n * hv..][..n * hv];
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
                heads_of(cx.kernels, &qs, ks, vs, &upto, c.attn_scale, &mut got);
                for (j, a) in at.iter().enumerate() {
                    o[a * hv..(a + 1) * hv].copy_from_slice(&got[j * hv..(j + 1) * hv]);
                }
            }
        }
    });
    Ok(out)
}

/// The keys and values of one session, each cache head in turn, `n`
/// positions of each.
struct Decoded {
    slot: usize,
    n: usize,
    keys: Vec<f32>,
    values: Vec<f32>,
}

/// Each session of `rows` with the positions its last row reaches: rows
/// come in the order their cache is written.
fn sessions(rows: &[Row]) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for r in rows {
        match out.iter_mut().find(|(slot, _)| *slot == r.slot) {
            Some((_, n)) => *n = r.pos + 1,
            None => out.push((r.slot, r.pos + 1)),
        }
    }
    out
}

/// The first `n` keys and values of every cache head of `kv`, a position
/// of a head to each chunk of the pool; None when the heap has no room for
/// them, asked before a key is decoded.
fn decode(cx: Ctx, layer: usize, kv: &KvCache, slot: usize, n: usize) -> Option<Decoded> {
    let (kv_heads, hd, hv) = cx.cfg.cache();
    let (mut keys, mut values) = (zeroed(kv_heads * n * hd)?, zeroed(kv_heads * n * hv)?);
    cx.pool.chunks(&mut keys, hd, &|i, o| kv.key(cx.kernels, layer, i % n, i / n, o));
    cx.pool.chunks(&mut values, hv, &|i, o| kv.value(cx.kernels, layer, i % n, i / n, o));
    Some(Decoded { slot, n, keys, values })
}
