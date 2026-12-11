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
//! Routed experts kept across waves: a second wave over experts the first
//! read reads them from memory, gives the uncached model bits and counts
//! its hits; the budget is never exceeded, the least recently used expert
//! goes first, and a budget of nothing keeps nothing.

use super::forward::{bits, open, Open};
use crate::memory::Memory;
use core::cell::RefCell;
use tide_engine::forward::Row;
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::Ffn;
use tide_engine::pool::Serial;
use tide_engine::tide::{wave, Hooks, Plan, Prefetch, Recent, SpanBuf, Tide};

/// One wave of `tokens` as a prompt: the logits of the last row, the bytes read.
fn run(m: &Open, recent: Option<&RefCell<Recent>>, tokens: &[u32]) -> (Vec<u32>, u64) {
    let mut io = Memory::new(&m.file);
    let plan = Plan::new(&m.refs, &mut io).unwrap();
    let hooks = Hooks { recent, ..Hooks::default() };
    let t =
        Tide { pool: &Serial, kernels: &SCALAR, cfg: &m.cfg, refs: &m.refs, plan: &plan, hooks };
    let rows: Vec<Row> = (0..tokens.len()).map(|pos| Row { slot: 0, pos }).collect();
    let before = io.bytes_read();
    let l =
        wave(&t, &mut io, &rows, tokens, &mut [KvCache::f16(&m.cfg)], &[tokens.len() - 1]).unwrap();
    (bits(&l), io.bytes_read() - before)
}

/// The bytes of one routed expert in the tiny model.
fn expert(m: &Open) -> u64 {
    let Ffn::Moe { gate, up, down, .. } = &m.refs.layers[0].ffn else { unreachable!() };
    (gate.bytes + up.bytes + down.bytes) / m.cfg.experts.unwrap().count as u64
}

const PROMPT: [u32; 6] = [7, 8, 9, 10, 11, 12];

#[test]
fn a_second_wave_reads_its_experts_from_memory_with_the_same_bits() {
    for arch in ["qwen3moe", "deepseek2"] {
        let m = open(arch);
        let (plain, plain_read) = run(&m, None, &PROMPT);
        let recent = RefCell::new(Recent::new(u64::MAX));
        let (first, first_read) = run(&m, Some(&recent), &PROMPT);
        let misses = recent.borrow().misses;
        assert_eq!(
            (first, recent.borrow().hits),
            (plain.clone(), 0),
            "{arch}: cold, the same bits"
        );
        assert!(first_read >= plain_read - plain_read / 10, "{arch}: {first_read} vs {plain_read}");
        let (second, second_read) = run(&m, Some(&recent), &PROMPT);
        let r = recent.borrow();
        assert_eq!(second, plain, "{arch}: warm, the same bits");
        assert_eq!(
            (r.hits, r.misses),
            (misses, misses),
            "{arch}: every expert asked again is held"
        );
        assert!(second_read < first_read, "{arch}: {second_read} read warm, {first_read} cold");
        assert_eq!(r.len() as u64, misses, "{arch}: one kept per expert read");
    }
}

#[test]
fn the_budget_holds_and_its_bits_are_the_models() {
    let m = open("qwen3moe");
    let (plain, _) = run(&m, None, &PROMPT);
    let budget = 2 * expert(&m) + expert(&m) / 2;
    let recent = RefCell::new(Recent::new(budget));
    for _ in 0..3 {
        assert_eq!(run(&m, Some(&recent), &PROMPT).0, plain);
        assert!(recent.borrow().held() <= budget, "{} held", recent.borrow().held());
    }
    assert!(recent.borrow().len() <= 2);
    let none = RefCell::new(Recent::new(0));
    assert_eq!(run(&m, Some(&none), &PROMPT).0, plain);
    assert_eq!((none.borrow().hits, none.borrow().len(), none.borrow().held()), (0, 0, 0));
}

fn buf(n: usize) -> Vec<SpanBuf> {
    vec![SpanBuf { base: 0, bytes: vec![0; n], start: 0, len: n }]
}

#[test]
fn the_least_recently_used_expert_goes_first() {
    let mut r = Recent::new(300);
    assert!(r.keep(0, 1, buf(100)).is_empty());
    assert!(r.keep(0, 2, buf(100)).is_empty());
    assert!(r.keep(0, 3, buf(100)).is_empty());
    assert!(r.ask(0, 1), "1 used again, so 2 is now the oldest");
    let gone = r.keep(1, 4, buf(150));
    assert_eq!(gone.iter().map(|b| b.bytes.len()).sum::<usize>(), 200, "2 and 3 went");
    assert!(r.ask(0, 1) && r.ask(1, 4) && !r.ask(0, 2) && !r.ask(0, 3));
    assert_eq!(r.held(), 250);
    assert_eq!(r.keep(2, 5, buf(301)).len(), 1, "over the whole budget, handed back");
    assert_eq!(r.keep(0, 1, buf(10)).len(), 1, "held already, handed back");
    assert_eq!((r.hits, r.misses), (3, 2));
}

#[test]
fn a_pooled_buffer_is_kept_at_its_data_not_its_allocation() {
    let mut r = Recent::new(4096);
    let big = SpanBuf { base: 0, bytes: vec![7; 1 << 20], start: 16, len: 100 };
    assert!(r.keep(0, 0, vec![big]).is_empty(), "fits once cut to its data");
    assert!(r.held() >= 116 && r.held() < 4096, "{} held", r.held());
}
