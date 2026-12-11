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
//! A model split across files, as gguf-split writes it, joins into the
//! model the whole file is: the same tensors, the same logits resident and
//! streamed; parts out of order, missing, cut short or miscounted are
//! refused.

use super::forward::bits;
use crate::build::{gguf, Meta};
use crate::memory::Memory;
use crate::tiny::{model, pieces};
use tide_engine::forward::{forward, logits, Ctx, Row};
use tide_engine::gguf::{Gguf, GgufError, PART_ALIGN};
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::{Config, ModelRefs, Resident};
use tide_engine::pool::Serial;
use tide_engine::tide::{wave, Hooks, Plan, Tide};

/// The tiny model in three parts, the first holding the metadata.
pub(super) fn parts(arch: &'static str) -> Vec<Vec<u8>> {
    let (mut meta, ts) = pieces(arch, 11);
    let n = ts.len();
    let cuts = [0, n / 3, 2 * n / 3, n];
    meta.extend([
        ("split.no", Meta::U32(0)),
        ("split.count", Meta::U32(3)),
        ("split.tensors.count", Meta::U32(n as u32)),
    ]);
    let mut out = vec![gguf(&meta, &ts[..cuts[1]])];
    for no in 1..3u32 {
        let meta = [("split.no", Meta::U32(no)), ("split.count", Meta::U32(3))];
        out.push(gguf(&meta, &ts[cuts[no as usize]..cuts[no as usize + 1]]));
    }
    out
}

fn join(parts: &[Vec<u8>]) -> Result<Gguf, GgufError> {
    Gguf::join(parts.iter().map(|p| (Gguf::parse(p).unwrap(), p.len() as u64)).collect())
}

/// The parts laid where the engine expects them, the gaps zero.
pub(super) fn laid(parts: &[Vec<u8>]) -> Vec<u8> {
    let lens: Vec<u64> = parts.iter().map(|p| p.len() as u64).collect();
    let mut out = Vec::new();
    for (p, start) in parts.iter().zip(Gguf::part_starts(&lens)) {
        out.resize(start as usize, 0);
        out.extend_from_slice(p);
    }
    out
}

#[test]
fn parts_join_into_the_model() {
    for arch in ["qwen3", "llama", "qwen3moe"] {
        let whole = model(arch, 11);
        let g = Gguf::parse(&whole).unwrap();
        let (cfg, refs) =
            (Config::read(&g).unwrap(), ModelRefs::read(&g, &Config::read(&g).unwrap()).unwrap());
        let p = parts(arch);
        let j = join(&p).unwrap();
        assert_eq!(j.part_count(), Ok(3));
        let (jcfg, jrefs) =
            (Config::read(&j).unwrap(), ModelRefs::read(&j, &Config::read(&j).unwrap()).unwrap());
        assert_eq!(jcfg, cfg);
        let file = laid(&p);
        assert!(Gguf::part_starts(&[1, 1, 1]).iter().all(|s| s % PART_ALIGN == 0));
        let tokens = [5u32, 9, 2];
        let rows: Vec<Row> = (0..tokens.len()).map(|pos| Row { slot: 0, pos }).collect();
        let run = |file: &[u8], refs: &ModelRefs| {
            let store = Resident { file };
            let cx = Ctx { pool: &Serial, kernels: &SCALAR, store: &store, cfg: &cfg, refs };
            let h = forward(cx, &rows, &tokens, &mut [KvCache::f16(&cfg)]);
            bits(&logits(cx, &h[2 * cfg.n_embd..]))
        };
        let want = run(&whole, &refs);
        assert_eq!(run(&file, &jrefs), want, "{arch} resident");
        let mut io = Memory::new(&file);
        let plan = Plan::new(&jrefs, &mut io).unwrap();
        let t = Tide {
            pool: &Serial,
            kernels: &SCALAR,
            cfg: &cfg,
            refs: &jrefs,
            plan: &plan,
            hooks: Hooks::default(),
        };
        let streamed = wave(&t, &mut io, &rows, &tokens, &mut [KvCache::f16(&cfg)], &[2]).unwrap();
        assert_eq!(bits(&streamed), want, "{arch} streamed");
    }
}

#[test]
fn bad_parts_are_refused() {
    let p = parts("qwen3");
    let bad = GgufError::Malformed;
    assert_eq!(join(&[p[0].clone(), p[2].clone(), p[1].clone()]).err(), Some(bad), "order");
    assert_eq!(join(&p[..2]).err(), Some(bad), "missing");
    assert_eq!(
        join(&[p[0].clone(), p[1].clone(), p[2].clone(), p[2].clone()]).err(),
        Some(bad),
        "extra"
    );
    assert!(join(&p[1..]).is_err(), "no first part");
    let cut: Vec<(Gguf, u64)> =
        p.iter().map(|b| (Gguf::parse(b).unwrap(), b.len() as u64 - 1)).collect();
    assert_eq!(Gguf::join(cut).err(), Some(bad), "cut short");
    let (mut meta, ts) = pieces("qwen3", 11);
    meta.extend([
        ("split.no", Meta::U32(0)),
        ("split.count", Meta::U32(1)),
        ("split.tensors.count", Meta::U32(1)),
    ]);
    assert_eq!(join(&[gguf(&meta, &ts)]).err(), Some(bad), "miscounted");
    let whole = model("qwen3", 11);
    assert_eq!(
        join(&[whole]).map(|g| g.part_count()).ok(),
        Some(Ok(1)),
        "a whole file is one part"
    );
}
