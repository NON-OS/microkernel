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
//! The tiny DeepSeek-V3 with its latent expansion split into `attn_k_b`
//! and `attn_v_b`, as newer conversions write it: it reads back split,
//! gives the logits of the whole expansion within f32 rounding, gives the
//! same bits on four threads as on one, and its batch equals its steps and
//! a streamed wave gives the resident bits.

use super::deepseek3::{agree, open, open_file};
use super::forward::Open;
use crate::tiny_ds3::split;
use tide_engine::forward::{forward, logits, Ctx, Row};
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::{Attn, Expand, Resident};
use tide_engine::pool::{Pool, Serial};

/// Four scoped threads, each taking every fourth chunk.
struct Four;

impl Pool for Four {
    fn chunks(&self, data: &mut [f32], chunk_len: usize, f: &(dyn Fn(usize, &mut [f32]) + Sync)) {
        let mut lanes: [Vec<(usize, &mut [f32])>; 4] = Default::default();
        for (i, c) in data.chunks_mut(chunk_len).enumerate() {
            lanes[i % 4].push((i, c));
        }
        std::thread::scope(|s| {
            for lane in lanes {
                s.spawn(move || lane.into_iter().for_each(|(i, c)| f(i, c)));
            }
        });
    }
}

/// The logits of the last of `tokens`, run as one batch.
fn last_logits(m: &Open, tokens: &[u32]) -> Vec<f32> {
    on(&Serial, m, tokens)
}

fn on(pool: &dyn Pool, m: &Open, tokens: &[u32]) -> Vec<f32> {
    let store = Resident { file: &m.file };
    let cx = Ctx { pool, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let rows: Vec<Row> = (0..tokens.len()).map(|pos| Row { slot: 0, pos }).collect();
    let h = forward(cx, &rows, tokens, &mut [KvCache::f16(&m.cfg)]);
    logits(cx, &h[(tokens.len() - 1) * m.cfg.n_embd..])
}

#[test]
fn reads_back_split() {
    let m = open_file(split(11));
    for l in &m.refs.layers {
        assert!(matches!(l.attn, Attn::Mla { kv_b: Expand::Split { .. }, .. }));
    }
    assert!(matches!(open().refs.layers[0].attn, Attn::Mla { kv_b: Expand::Whole(_), .. }));
}

#[test]
fn split_matches_whole() {
    let tokens: Vec<u32> = (0..20u32).map(|i| (i * 11 + 5) % 64).collect();
    let whole = last_logits(&open(), &tokens);
    let parts = last_logits(&open_file(split(11)), &tokens);
    let scale = whole.iter().fold(0f32, |a, v| a.max(v.abs()));
    let worst = whole.iter().zip(&parts).fold(0f32, |a, (x, y)| a.max((x - y).abs()));
    assert!(scale > 0.1 && worst < 1e-3 * scale, "worst {worst} of {scale}");
}

#[test]
fn batch_steps_and_tide_agree() {
    agree(&open_file(split(11)));
}

#[test]
fn four_threads_give_the_serial_bits() {
    let m = open_file(split(11));
    let tokens: Vec<u32> = (0..12u32).map(|i| (i * 3 + 2) % 64).collect();
    let bits = |x: Vec<f32>| x.iter().map(|v| v.to_bits()).collect::<Vec<u32>>();
    assert_eq!(bits(on(&Four, &m, &tokens)), bits(on(&Serial, &m, &tokens)));
}
