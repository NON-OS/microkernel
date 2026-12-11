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
//! Whole units held in memory: a wave over a model held whole reads nothing
//! but its embedding rows, over a mixture of experts held whole only the
//! routed experts, and either gives the bits of the streamed model; a budget
//! holds the units that fit it, and held units and recent experts together
//! give the same bits.

use super::forward::{bits, open, Open};
use crate::memory::Memory;
use core::cell::RefCell;
use tide_engine::forward::Row;
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::pool::Serial;
use tide_engine::tide::{wave, Held, Hooks, Plan, Prefetch, Recent, Tide};

const PROMPT: [u32; 5] = [3, 9, 27, 81, 4];

/// One wave of PROMPT with `held` at `budget` bytes, and `recent` if any:
/// the logits of the last row, the bytes the wave read and the held bytes.
fn run(m: &Open, budget: Option<u64>, recent: Option<&RefCell<Recent>>) -> (Vec<u32>, u64, u64) {
    let mut io = Memory::new(&m.file);
    let plan = Plan::new(&m.refs, &mut io).unwrap();
    let held = budget.map(|b| Held::load(&plan, &mut io, b).unwrap());
    let hooks = Hooks { held: held.as_ref(), recent, ..Hooks::default() };
    let t =
        Tide { pool: &Serial, kernels: &SCALAR, cfg: &m.cfg, refs: &m.refs, plan: &plan, hooks };
    let rows: Vec<Row> = (0..PROMPT.len()).map(|pos| Row { slot: 0, pos }).collect();
    let before = io.bytes_read();
    let l = wave(&t, &mut io, &rows, &PROMPT, &mut [KvCache::f16(&m.cfg)], &[PROMPT.len() - 1])
        .unwrap();
    (bits(&l), io.bytes_read() - before, held.map_or(0, |h| h.bytes()))
}

/// The bytes the wave reads for the embedding rows of PROMPT.
fn rows_read(m: &Open) -> u64 {
    PROMPT.len() as u64 * m.refs.embd.row_bytes() as u64
}

#[test]
fn a_model_held_whole_reads_only_its_embedding_rows() {
    for arch in ["qwen3", "llama"] {
        let m = open(arch);
        let (plain, plain_read, _) = run(&m, None, None);
        let (whole, read, bytes) = run(&m, Some(u64::MAX), None);
        assert_eq!(whole, plain, "{arch}: the streamed model's bits");
        assert_eq!(read, rows_read(&m), "{arch}: only the embedding rows");
        assert_eq!(bytes + read, plain_read, "{arch}: what the stream read is what is held");
    }
}

#[test]
fn a_mixture_held_whole_reads_only_its_routed_experts() {
    for arch in ["qwen3moe", "deepseek2"] {
        let m = open(arch);
        let (plain, plain_read, _) = run(&m, None, None);
        let (held, read, bytes) = run(&m, Some(u64::MAX), None);
        assert_eq!(held, plain, "{arch}: the streamed model's bits");
        assert_eq!(read + bytes, plain_read, "{arch}: held and read add up to the stream");
        assert!(read > rows_read(&m), "{arch}: the routed experts still stream");
        let recent = RefCell::new(Recent::new(u64::MAX));
        run(&m, Some(u64::MAX), Some(&recent));
        let (warm, warm_read, _) = run(&m, Some(u64::MAX), Some(&recent));
        assert_eq!(warm, plain, "{arch}: held and recent, the same bits");
        assert_eq!(warm_read, rows_read(&m), "{arch}: held units and kept experts read nothing");
    }
}

#[test]
fn a_budget_holds_the_units_that_fit_it() {
    let m = open("qwen3");
    let (plain, plain_read, _) = run(&m, None, None);
    let mut io = Memory::new(&m.file);
    let plan = Plan::new(&m.refs, &mut io).unwrap();
    let smallest = plan.units.iter().map(|u| u.bytes()).min().unwrap();
    let budget = plain_read / 2;
    let h = Held::load(&plan, &mut io, budget).unwrap();
    assert!(h.bytes() <= budget && h.bytes() >= smallest, "{} of {budget}", h.bytes());
    assert!(h.count() > 0 && h.count() < plan.units.len());
    let (half, read, bytes) = run(&m, Some(budget), None);
    assert_eq!(half, plain, "the streamed model's bits");
    assert_eq!((read + bytes, bytes), (plain_read, h.bytes()));
    assert_eq!(run(&m, Some(0), None).1, plain_read, "a budget of nothing holds nothing");
}
