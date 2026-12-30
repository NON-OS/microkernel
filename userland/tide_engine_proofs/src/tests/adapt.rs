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
//! The head adapter of a drafter trained on the tokens of a target: on held-out
//! places the adapted drafter proposes the target token more often; the
//! same examples give the same adapter byte for byte; its file reads back;
//! an untrained adapter changes no logit.

use super::forward::Open;
use crate::tiny::model;
use tide_engine::adapt::train::{accepted, example, train, Example};
use tide_engine::adapt::Head;
use tide_engine::forward::{forward, logits, Ctx, Row};
use tide_engine::gguf::Gguf;
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::{Config, ModelRefs, Resident};
use tide_engine::pool::Serial;

pub(super) fn opened(seed: u64) -> Open {
    let file = model("qwen3", seed);
    let g = Gguf::parse(&file).unwrap();
    let cfg = Config::read(&g).unwrap();
    let refs = ModelRefs::read(&g, &cfg).unwrap();
    Open { file, cfg, refs }
}

/// The final hidden states of `tokens`, one row each.
fn hidden(m: &Open, tokens: &[u32]) -> Vec<f32> {
    let store = Resident { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let rows: Vec<Row> = (0..tokens.len()).map(|pos| Row { slot: 0, pos }).collect();
    forward(cx, &rows, tokens, &mut [KvCache::f16(&m.cfg)]).unwrap()
}

/// The target greedy continuation of `prompt`, `n` tokens.
fn continued(m: &Open, prompt: &[u32], n: usize) -> Vec<u32> {
    let store = Resident { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let mut seq = prompt.to_vec();
    for _ in 0..n {
        let h = hidden(m, &seq);
        let last = &h[(seq.len() - 1) * m.cfg.n_embd..];
        let l = logits(cx, last);
        let best = (0..l.len()).max_by(|a, b| l[*a].total_cmp(&l[*b]).then(b.cmp(a))).unwrap();
        seq.push(best as u32);
    }
    seq
}

/// The drafter examples along the target continuations of `prompts`.
pub(super) fn examples(drafter: &Open, target: &Open, prompts: &[[u32; 3]]) -> Vec<Example> {
    let store = Resident { file: &drafter.file };
    let cx = Ctx {
        pool: &Serial,
        kernels: &SCALAR,
        store: &store,
        cfg: &drafter.cfg,
        refs: &drafter.refs,
    };
    let e = drafter.cfg.n_embd;
    let mut out = Vec::new();
    for p in prompts {
        let seq = continued(target, p, 12);
        let h = hidden(drafter, &seq);
        for t in p.len() - 1..seq.len() - 1 {
            out.push(example(cx, &h[t * e..(t + 1) * e], seq[t + 1]));
        }
    }
    out
}

/// The digest of the trained adapter, taken on x86_64; aarch64 makes the same.
const PINNED: &str = "fdfdd1870a0aa7e33e98ef8065bfef9156cd4288dd07631a18b0fbb2bcdd3679";

#[test]
fn an_adapter_trained_on_the_target_s_tokens_agrees_with_it_more() {
    let (drafter, target) = (opened(11), opened(29));
    let prompts: Vec<[u32; 3]> =
        (0..40u32).map(|i| [i % 64, (i * 7 + 3) % 64, (i * 13 + 5) % 64]).collect();
    let (learn, held) = prompts.split_at(32);
    let (learn, held) = (examples(&drafter, &target, learn), examples(&drafter, &target, held));
    let fresh = Head::new([3; 32], drafter.cfg.n_embd, drafter.cfg.n_vocab, 1);
    let before = accepted(&fresh, &held);
    let mut head = fresh.clone();
    train(&mut head, &learn, 8, 0.05);
    let after = accepted(&head, &held);
    println!("held-out acceptance {before} -> {after} of {}", held.len());
    assert!(after > before, "held-out acceptance {before} -> {after} of {}", held.len());
    let mut again = fresh.clone();
    train(&mut again, &learn, 8, 0.05);
    assert_eq!(again.digest(), head.digest(), "the same examples, the same adapter");
    let hex: String = head.digest().iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex, PINNED, "the same adapter on every machine");
    let read = Head::read(&head.file(), drafter.cfg.n_embd, drafter.cfg.n_vocab);
    assert_eq!(read.as_ref(), Some(&head));
    assert_eq!(Head::read(&head.file()[1..], drafter.cfg.n_embd, drafter.cfg.n_vocab), None);
    let mut row: Vec<f32> = (0..drafter.cfg.n_vocab).map(|i| i as f32 * 0.01).collect();
    let base = row.clone();
    fresh.apply(&learn[0].x, &mut row);
    assert_eq!(row, base, "an untrained adapter changes nothing");
}
