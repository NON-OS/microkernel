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
//! gives the same bits on four threads as on one, and its batch equals its
//! steps and a streamed wave gives the resident bits. Its attention
//! against the whole expansion is in `deepseek3_absorb`.

use super::deepseek3::{agree, open, open_file};
use super::forward::Open;
use crate::build::Meta;
use crate::tiny_ds::{RANK, ROT};
use crate::tiny_ds3::{split, split_edited};
use tide_engine::forward::{forward, logits, Ctx, Row};
use tide_engine::gguf::{Gguf, GgufError};
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::Config;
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

/// The logits of the last of `tokens`, run as one batch on `pool`.
fn on(pool: &dyn Pool, m: &Open, tokens: &[u32]) -> Vec<f32> {
    let store = Resident { file: &m.file };
    let cx = Ctx { pool, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let rows: Vec<Row> = (0..tokens.len()).map(|pos| Row { slot: 0, pos }).collect();
    let h = forward(cx, &rows, tokens, &mut [KvCache::f16(&m.cfg)]).unwrap();
    logits(cx, &h[(tokens.len() - 1) * m.cfg.n_embd..])
}

#[test]
fn reads_back_split() {
    let m = open_file(split(11));
    for l in &m.refs.layers {
        assert!(matches!(l.attn, Attn::Mla { kv_b: Expand::Split { .. }, .. }));
    }
    let whole = open();
    assert!(matches!(whole.refs.layers[0].attn, Attn::Mla { kv_b: Expand::Whole(_), .. }));
    let shape =
        |c: &tide_engine::model::Config| (c.n_head_kv, c.head_dim, c.head_dim_v, c.attn_scale);
    assert_eq!(shape(&m.cfg), shape(&whole.cfg), "the _mla keys give the heads");
}

#[test]
fn absorbed_keys_must_be_the_latent() {
    for (key, wrong) in [("key_length", RANK + ROT + 2), ("value_length", RANK - 32)] {
        let file = split_edited(11, &|meta| {
            for (k, v) in meta.iter_mut() {
                if *k == format!("deepseek2.attention.{key}") {
                    *v = Meta::U32(wrong as u32);
                }
            }
        });
        let g = Gguf::parse(&file).unwrap();
        assert_eq!(Config::read(&g).err(), Some(GgufError::Malformed), "{key}");
    }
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
