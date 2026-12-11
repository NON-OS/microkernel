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
//! Causal attention for every row and head at once: each row attends to its
//! own session positions up to its own, through the cache of the session.

use super::dot8;
use crate::kv::KvCache;
use crate::model::Config;
use crate::pool::Pool;
use crate::quant::{f16_to_f32, f32_to_f16};
use alloc::vec;
use alloc::vec::Vec;

use super::Row;

/// `q` holds the query heads of each row; the result, the attended values of each row.
/// Every row keys and values are already in the cache of its session.
pub fn attend(
    pool: &dyn Pool,
    c: &Config,
    layer: usize,
    rows: &[Row],
    q: &[f32],
    kvs: &[KvCache],
) -> Vec<f32> {
    let hd = c.head_dim;
    let group = c.n_head / c.n_head_kv;
    let scale = 1.0 / libm::sqrtf(hd as f32);
    let mut out = vec![0f32; rows.len() * c.q_dim()];
    pool.chunks(&mut out, hd, &|i, o| {
        let (row, head) = (&rows[i / c.n_head], i % c.n_head);
        let kv = &kvs[row.slot];
        // The query meets f16 keys in f16, as ggml rounds it.
        let qh: Vec<f32> =
            q[i * hd..(i + 1) * hd].iter().map(|v| f16_to_f32(f32_to_f16(*v))).collect();
        let mut k = vec![0f32; hd];
        let mut scores: Vec<f32> = (0..=row.pos)
            .map(|t| {
                kv.key(layer, t, head / group, hd, &mut k);
                dot8(&qh, &k) * scale
            })
            .collect();
        let max = scores.iter().fold(f32::NEG_INFINITY, |m, s| m.max(*s));
        let mut sum = 0f32;
        for s in scores.iter_mut() {
            *s = libm::expf(*s - max);
            sum += *s;
        }
        let inv = 1.0 / sum;
        let mut v = vec![0f32; hd];
        for (t, s) in scores.iter().enumerate() {
            kv.value(layer, t, head / group, hd, &mut v);
            let p = s * inv;
            for (acc, x) in o.iter_mut().zip(&v) {
                *acc += p * x;
            }
        }
    });
    out
}
