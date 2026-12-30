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
//! A decoding step hands attention to the pool one task to each cache
//! head of a row, so the keys and values of a cache head are decoded once
//! for all the query heads that read them; a prompt attended in blocks of
//! rows decodes its cache once for the wave, not once for each block.

use super::forward::open;
use crate::tiny::LAYERS;
use std::sync::Mutex;
use tide_engine::forward::{forward, Ctx, Row};
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::Resident;
use tide_engine::pool::{Pool, Serial};

/// Runs every chunk in turn, keeping the length and chunk of each round.
struct Tally(Mutex<Vec<(usize, usize)>>);

impl Pool for Tally {
    fn chunks(&self, data: &mut [f32], chunk_len: usize, f: &(dyn Fn(usize, &mut [f32]) + Sync)) {
        self.0.lock().unwrap().push((data.len(), chunk_len));
        data.chunks_mut(chunk_len).enumerate().for_each(|(i, c)| f(i, c));
    }
}

/// The rounds a step of `rows` decoding rows posts, after a prompt of
/// three tokens in each of their sessions.
fn rounds(rows: usize) -> (Vec<(usize, usize)>, usize, usize) {
    let m = open("qwen3");
    let store = Resident { file: &m.file };
    let mut kv: Vec<KvCache> = (0..rows).map(|_| KvCache::f16(&m.cfg)).collect();
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let prompt: Vec<Row> =
        (0..rows).flat_map(|slot| (0..3).map(move |pos| Row { slot, pos })).collect();
    let tokens: Vec<u32> = (0..prompt.len() as u32).map(|t| 1 + t % 7).collect();
    forward(cx, &prompt, &tokens, &mut kv).unwrap();
    let tally = Tally(Mutex::new(Vec::new()));
    let step: Vec<Row> = (0..rows).map(|slot| Row { slot, pos: 3 }).collect();
    forward(Ctx { pool: &tally, ..cx }, &step, &vec![4; rows], &mut kv).unwrap();
    let c = m.cfg;
    let (kv_heads, _, hv) = c.cache();
    let heads = rows * c.n_head * hv;
    let rounds = tally.0.into_inner().unwrap();
    (rounds, heads, heads / (rows * kv_heads))
}

#[test]
fn one_row_attends_in_a_task_to_each_cache_head() {
    let (rounds, heads, grouped) = rounds(1);
    let attended = rounds.iter().filter(|r| **r == (heads, grouped)).count();
    assert_eq!(attended, LAYERS, "{rounds:?}");
    assert_eq!(heads / grouped, 2);
}

#[test]
fn two_rows_attend_in_a_task_to_each_cache_head_of_each() {
    let (rounds, heads, grouped) = rounds(2);
    let attended = rounds.iter().filter(|r| **r == (heads, grouped)).count();
    assert_eq!(attended, LAYERS, "{rounds:?}");
    assert_eq!(heads / grouped, 4);
}

#[test]
fn a_prompt_in_blocks_decodes_its_cache_once_for_the_wave() {
    let m = open("qwen3");
    let store = Resident { file: &m.file };
    let mut kv = [KvCache::f16(&m.cfg)];
    let tally = Tally(Mutex::new(Vec::new()));
    let cx = Ctx { pool: &tally, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let rows: Vec<Row> = (0..20).map(|pos| Row { slot: 0, pos }).collect();
    let tokens: Vec<u32> = (0..20).map(|t| 1 + t % 7).collect();
    forward(cx, &rows, &tokens, &mut kv).unwrap();
    let (kv_heads, hd, hv) = m.cfg.cache();
    let rounds = tally.0.into_inner().unwrap();
    // Keys then values, each position of each cache head a chunk, once in
    // each layer for all three blocks of rows.
    let (keys, values) = ((kv_heads * 20 * hd, hd), (kv_heads * 20 * hv, hv));
    let decoded = rounds.iter().filter(|r| **r == keys || **r == values).count();
    assert_eq!(decoded, 2 * LAYERS, "{rounds:?}");
}
