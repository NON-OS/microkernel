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
//! A mixture of experts written smaller: keeping every expert gives back
//! the model, logit for logit; keeping some copies exactly their router
//! rows and expert rows and gives a model that runs; a profile top
//! experts are the most chosen; uneven or out-of-range keeps are refused.

use super::forward::bits;
use crate::tiny::{model, EXPERTS};
use tide_engine::forward::{forward, logits, Ctx, Row};
use tide_engine::gguf::{Gguf, GgufError, Piece};
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::{Config, Ffn, ModelRefs, Resident};
use tide_engine::pool::Serial;
use tide_engine::tide::Profile;

fn pruned(full: &[u8], keep: &[Vec<usize>]) -> Result<Vec<u8>, GgufError> {
    let g = Gguf::parse(full).unwrap();
    let key = g.arch_key(b"expert_count").unwrap();
    let r = g.without_experts(&key, EXPERTS as usize, keep)?;
    let mut out = r.header.clone();
    for p in &r.pieces {
        match p {
            Piece::Zeros(n) => out.resize(out.len() + *n as usize, 0),
            Piece::Copy { from, len } => {
                out.extend_from_slice(&full[*from as usize..(*from + *len) as usize])
            }
        }
    }
    assert_eq!(out.len() as u64, r.len());
    Ok(out)
}

fn last_logits(file: &[u8]) -> Vec<u32> {
    let g = Gguf::parse(file).unwrap();
    let cfg = Config::read(&g).unwrap();
    let refs = ModelRefs::read(&g, &cfg).unwrap();
    let store = Resident { file };
    let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &cfg, refs: &refs };
    let tokens = [3u32, 1, 4, 1, 5];
    let rows: Vec<Row> = (0..5).map(|pos| Row { slot: 0, pos }).collect();
    let h = forward(cx, &rows, &tokens, &mut [KvCache::f16(&cfg)]);
    bits(&logits(cx, &h[4 * cfg.n_embd..]))
}

fn moe_layers(arch: &'static str) -> Vec<bool> {
    let full = model(arch, 11);
    let g = Gguf::parse(&full).unwrap();
    let cfg = Config::read(&g).unwrap();
    ModelRefs::read(&g, &cfg)
        .unwrap()
        .layers
        .iter()
        .map(|l| matches!(l.ffn, Ffn::Moe { .. }))
        .collect()
}

#[test]
fn every_expert_kept_is_the_model() {
    for arch in ["qwen3moe", "deepseek2"] {
        let full = model(arch, 11);
        let all: Vec<Vec<usize>> = moe_layers(arch)
            .iter()
            .map(|m| if *m { (0..EXPERTS as usize).collect() } else { Vec::new() })
            .collect();
        assert_eq!(last_logits(&pruned(&full, &all).unwrap()), last_logits(&full), "{arch}");
    }
}

#[test]
fn some_experts_kept_are_their_bytes() {
    let full = model("qwen3moe", 11);
    let keep = vec![vec![1, 3]; moe_layers("qwen3moe").len()];
    let small = pruned(&full, &keep).unwrap();
    let (g, s) = (Gguf::parse(&full).unwrap(), Gguf::parse(&small).unwrap());
    let (cfg, scfg) = (Config::read(&g).unwrap(), Config::read(&s).unwrap());
    assert_eq!((scfg.experts.unwrap().count, scfg.experts.unwrap().used), (2, 2));
    assert!(small.len() < full.len());
    let (refs, srefs) = (ModelRefs::read(&g, &cfg).unwrap(), ModelRefs::read(&s, &scfg).unwrap());
    for (l, sl) in refs.layers.iter().zip(&srefs.layers) {
        let (
            Ffn::Moe { router, gate, up, down, .. },
            Ffn::Moe { router: sr, gate: sg, up: su, down: sd, .. },
        ) = (&l.ffn, &sl.ffn)
        else {
            panic!("a mixture")
        };
        for (t, st) in [(router, sr), (gate, sg), (up, su), (down, sd)] {
            let per = (t.bytes / 4) as usize;
            let want: Vec<u8> = [1usize, 3]
                .iter()
                .flat_map(|e| full[t.offset as usize + e * per..][..per].to_vec())
                .collect();
            assert_eq!(&small[st.offset as usize..st.end() as usize], &want[..]);
        }
    }
    assert_eq!(last_logits(&small), last_logits(&small), "it runs, the same each time");
}

#[test]
fn top_experts_and_refusals() {
    let mut p = Profile::new(3, 4);
    p.counts = vec![vec![5, 0, 9, 5], vec![0; 4], vec![1, 2, 2, 0]];
    assert_eq!(p.top(2).keep, vec![vec![0, 2], vec![], vec![1, 2]]);
    let full = model("qwen3moe", 11);
    assert_eq!(pruned(&full, &[vec![0, 1], vec![2]]).err(), Some(GgufError::Malformed), "uneven");
    assert_eq!(
        pruned(&full, &[vec![0, 4], vec![1, 2]]).err(),
        Some(GgufError::Malformed),
        "out of range"
    );
    assert_eq!(pruned(&full, &[vec![], vec![]]).err(), Some(GgufError::Malformed), "nothing kept");
}
