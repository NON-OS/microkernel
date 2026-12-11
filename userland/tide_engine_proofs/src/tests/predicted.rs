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
//! Experts read ahead on a prediction: with the units of the model held and a
//! predicting recent cache, each mixture of experts' layer predicts the next
//! layer experts and reads them behind its own; a cache that does not
//! predict reads nothing ahead. The bits are the streamed
//! those of model, a predicted expert the wave then asks for is a hit, every
//! prediction is counted, and with nothing held nothing is predicted.

use super::forward::{bits, open, Open};
use crate::memory::Memory;
use core::cell::RefCell;
use tide_engine::forward::Row;
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::pool::Serial;
use tide_engine::tide::{wave, Held, Hooks, Plan, Prefetch, Recent, Tide};

const PROMPT: [u32; 4] = [5, 17, 2, 40];

/// One wave of PROMPT, every unit held when `hold`, the experts in
/// `recent`: the last row logits and the bytes the wave read.
fn run(m: &Open, hold: bool, recent: Option<&RefCell<Recent>>) -> (Vec<u32>, u64) {
    let mut io = Memory::new(&m.file);
    let plan = Plan::new(&m.refs, &mut io).unwrap();
    let held = hold.then(|| Held::load(&plan, &mut io, u64::MAX).unwrap());
    let hooks = Hooks { held: held.as_ref(), recent, ..Hooks::default() };
    let t =
        Tide { pool: &Serial, kernels: &SCALAR, cfg: &m.cfg, refs: &m.refs, plan: &plan, hooks };
    let rows: Vec<Row> = (0..PROMPT.len()).map(|pos| Row { slot: 0, pos }).collect();
    let before = io.bytes_read();
    let l = wave(&t, &mut io, &rows, &PROMPT, &mut [KvCache::f16(&m.cfg)], &[PROMPT.len() - 1])
        .unwrap();
    (bits(&l), io.bytes_read() - before)
}

#[test]
fn predicted_experts_are_read_ahead_with_the_models_bits() {
    let m = open("qwen3moe");
    let (plain, _) = run(&m, false, None);
    let recent = RefCell::new(Recent::new(u64::MAX).predicting());
    let (got, _) = run(&m, true, Some(&recent));
    let r = recent.borrow();
    assert_eq!(got, plain, "the streamed model's bits");
    assert!(r.predicted > 0, "the second layer's experts predicted by the first");
    let (used, all) = (r.predicted_used, r.predicted);
    assert!(used > 0 && used <= all, "{used} of {all} predictions used");
    assert_eq!(r.hits, r.predicted_used, "on a cold cache, a hit is a prediction used");
    assert_eq!(r.len() as u64, r.misses + r.predicted, "each expert read is kept");
}

#[test]
fn a_mixture_whose_only_moe_layer_follows_a_dense_one_predicts_nothing() {
    // The tiny deepseek2: layer 0 dense, layer 1 the only mixture of experts.
    let m = open("deepseek2");
    let (plain, _) = run(&m, false, None);
    let recent = RefCell::new(Recent::new(u64::MAX).predicting());
    assert_eq!(run(&m, true, Some(&recent)).0, plain);
    assert_eq!(recent.borrow().predicted, 0);
}

#[test]
fn nothing_is_predicted_unless_the_next_layer_is_held() {
    let m = open("qwen3moe");
    let recent = RefCell::new(Recent::new(u64::MAX).predicting());
    run(&m, false, Some(&recent));
    assert_eq!(recent.borrow().predicted, 0);
    let small = RefCell::new(Recent::new(0).predicting());
    let (plain, _) = run(&m, false, None);
    assert_eq!(run(&m, true, Some(&small)).0, plain, "a cache that keeps nothing drops each one");
    assert_eq!(small.borrow().len(), 0);
}

#[test]
fn a_cache_that_does_not_predict_reads_nothing_ahead() {
    let m = open("qwen3moe");
    let recent = RefCell::new(Recent::new(u64::MAX));
    run(&m, true, Some(&recent));
    assert_eq!((recent.borrow().predicted, recent.borrow().hits), (0, 0));
}
