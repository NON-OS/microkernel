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
//! The tiny models open with the shape they were written with, and a prompt
//! run as one batch gives exactly what it gives a token at a time.

use crate::tiny::{self, model};
use tide_engine::forward::{forward, logits, Ctx, Row};
use tide_engine::gguf::Gguf;
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::{ranges, Arch, Attn, Config, ModelRefs, Resident};
use tide_engine::pool::Serial;

pub struct Open {
    pub file: Vec<u8>,
    pub cfg: Config,
    pub refs: ModelRefs,
}

pub fn open(arch: &'static str) -> Open {
    let file = model(arch, 11);
    let g = Gguf::parse(&file).unwrap();
    let cfg = Config::read(&g).unwrap();
    let refs = ModelRefs::read(&g, &cfg).unwrap();
    Open { file, cfg, refs }
}

#[test]
fn shapes_are_read_back() {
    let m = open("qwen3");
    assert_eq!(m.cfg.arch, Arch::Qwen3);
    let c = m.cfg;
    assert_eq!(
        (c.n_layer, c.n_embd, c.n_ff, c.n_head, c.n_head_kv),
        (tiny::LAYERS, 256, 512, 4, 2)
    );
    assert_eq!((c.head_dim, c.n_vocab, c.rope_base), (64, 64, 1e6));
    assert!(matches!(m.refs.layers[0].attn, Attn::Gqa { norm: Some(_), bias: None, .. }));
    assert_eq!(m.refs.output, m.refs.embd, "no output tensor: tied to the embedding");
    let m = open("qwen2");
    assert!(matches!(m.refs.layers[1].attn, Attn::Gqa { norm: None, bias: Some(_), .. }));
    let spans = ranges(&m.refs.layers[1].core());
    let (start, end) = (spans[0].0, spans[spans.len() - 1].1);
    assert!(start < end && end <= m.file.len() as u64);
}

fn prefill_equals_stepping(arch: &'static str) {
    let m = open(arch);
    let store = Resident { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &m.cfg, refs: &m.refs };
    let tokens = [3u32, 17, 42, 5, 63, 0, 9];
    let rows: Vec<Row> = (0..tokens.len()).map(|pos| Row { slot: 0, pos }).collect();
    let mut kv = [KvCache::f16(&m.cfg)];
    let whole = forward(cx, &rows, &tokens, &mut kv).unwrap();
    let mut kv1 = [KvCache::f16(&m.cfg)];
    let mut stepped = Vec::new();
    for (pos, t) in tokens.iter().enumerate() {
        stepped.extend(forward(cx, &[Row { slot: 0, pos }], &[*t], &mut kv1).unwrap());
    }
    assert_eq!(bits(&whole), bits(&stepped), "{arch}: batch and steps differ");
    let l = logits(cx, &whole[whole.len() - m.cfg.n_embd..]);
    assert_eq!(l.len(), m.cfg.n_vocab);
    assert!(l.iter().all(|v| v.is_finite()));
}

pub fn bits(x: &[f32]) -> Vec<u32> {
    x.iter().map(|v| v.to_bits()).collect()
}

#[test]
fn a_prompt_in_one_batch_is_the_prompt_in_steps() {
    prefill_equals_stepping("qwen3");
    prefill_equals_stepping("qwen2");
}
