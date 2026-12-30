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
//! Teacher-forced agreement: two caches read the same tokens, and at each
//! position the model top token is compared, so one early difference does
//! not count against every position after it.

use tide_abi::KvBits;
use tide_engine::forward::{forward, logits, Ctx, Row};
use tide_engine::kv::KvCache;

/// The top token at each position after `prefix` and `question`, through a
/// cache of `bits`, as the model reads `continuation`.
fn tops(cx: Ctx, prefix: &[u32], question: &[u32], continuation: &[u32], bits: KvBits) -> Vec<u32> {
    let tokens: Vec<u32> = prefix.iter().chain(question).chain(continuation).copied().collect();
    let rows: Vec<Row> = (0..tokens.len()).map(|pos| Row { slot: 0, pos }).collect();
    let Some(cache) = KvCache::for_model(cx.cfg, bits) else { return Vec::new() };
    let Ok(h) = forward(cx, &rows, &tokens, &mut [cache]) else { return Vec::new() };
    let e = cx.cfg.n_embd;
    let from = prefix.len() + question.len() - 1;
    let l = logits(cx, &h[from * e..(tokens.len() - 1) * e]);
    l.chunks_exact(cx.cfg.n_vocab)
        .map(|row| {
            row.iter().enumerate().fold(0, |best, (i, v)| if *v > row[best] { i } else { best })
                as u32
        })
        .collect()
}

/// The share of positions, over every session, where `bits` and f16 agree.
pub fn agreement(
    cx: Ctx,
    prefix: &[u32],
    questions: &[[u32; 6]],
    reference: &[Vec<u32>],
    bits: KvBits,
) -> f64 {
    let (mut same, mut all) = (0usize, 0usize);
    for (q, cont) in questions.iter().zip(reference) {
        let a = tops(cx, prefix, q, cont, KvBits::F16);
        let b = tops(cx, prefix, q, cont, bits);
        same += a.iter().zip(&b).filter(|(x, y)| x == y).count();
        all += a.len();
    }
    same as f64 / all.max(1) as f64
}
