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
//! A wave of many rows has its attention done in blocks of rows, each
//! the keys of the session decoded once a block: two sessions' prompts interleaved
//! in one wave give every row the bits it has when each row is run alone,
//! on one thread and on four.

use super::forward::{bits, open};
use tide_bench::Threads;
use tide_engine::forward::{forward, Ctx, Row};
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::Resident;
use tide_engine::pool::{Pool, Serial};

/// Session the 13 tokens of 0 and session the 10, interleaved of 1: 23 rows.
fn rows() -> Vec<(Row, u32)> {
    let mut out = Vec::new();
    for pos in 0..13 {
        out.push((Row { slot: 0, pos }, (3 + pos as u32 * 7) % 40));
        if pos < 10 {
            out.push((Row { slot: 1, pos }, 39 - pos as u32 * 3));
        }
    }
    out
}

fn wave(pool: &dyn Pool) -> Vec<u32> {
    let m = open("qwen3");
    let store = Resident { file: &m.file };
    let cx = Ctx { pool, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let mut kvs = [KvCache::f16(&m.cfg), KvCache::f16(&m.cfg)];
    let (rs, toks): (Vec<Row>, Vec<u32>) = rows().into_iter().unzip();
    bits(&forward(cx, &rs, &toks, &mut kvs).unwrap())
}

fn alone() -> Vec<u32> {
    let m = open("qwen3");
    let store = Resident { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let mut kvs = [KvCache::f16(&m.cfg), KvCache::f16(&m.cfg)];
    rows()
        .into_iter()
        .flat_map(|(r, t)| bits(&forward(cx, &[r], &[t], &mut kvs).unwrap()))
        .collect()
}

#[test]
fn a_wave_in_blocks_of_rows_is_its_rows_alone() {
    let want = alone();
    assert_eq!(wave(&Serial), want, "one thread");
    assert_eq!(wave(&Threads::new(4).unwrap()), want, "four threads");
}
