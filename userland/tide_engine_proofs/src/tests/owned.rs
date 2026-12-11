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
//! A split model read part by part from a source that only reads a part at
//! an offset: its headers join into the model, and the runners that own a
//! model, streaming it (`Riding`) or holding it (`Held`), give the whole
//! the logits of the file, the kept experts of a fitted model read once. A span past the
//! parts is refused.

use super::forward::bits;
use super::split::{laid, parts};
use crate::tiny::model;
use tide_engine::engine::{Held, Riding, Runner};
use tide_engine::forward::Row;
use tide_engine::gguf::Gguf;
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::{Config, ModelRefs};
use tide_engine::pool::Serial;
use tide_engine::tide::{ExpertCache, Fitted, IoError, PartRead, Parts, Plan, Prefetch};

struct Files(Vec<Vec<u8>>);

impl PartRead for Files {
    fn read(&mut self, part: usize, offset: u64, out: &mut [u8]) -> Result<usize, IoError> {
        let f = self.0.get(part).ok_or(IoError::Device)?;
        // A few bytes at a time, as a source may return short reads.
        let from = (offset as usize).min(f.len());
        let n = out.len().min(f.len() - from).min(1000);
        out[..n].copy_from_slice(&f[from..from + n]);
        Ok(n)
    }
}

fn run(r: &mut dyn Runner, cfg: &Config) -> Vec<u32> {
    let tokens = [4u32, 8, 15, 16];
    let rows: Vec<Row> = (0..4).map(|pos| Row { slot: 0, pos }).collect();
    bits(&r.run(&rows, &tokens, &mut [KvCache::f16(cfg)], &[3]).unwrap())
}

#[test]
fn owned_runners_on_parts() {
    for arch in ["qwen3", "qwen3moe", "deepseek2"] {
        let p = parts(arch);
        let lens: Vec<u64> = p.iter().map(|b| b.len() as u64).collect();
        let mut io = Parts::new(Files(p.clone()), &lens);
        let heads = (0..p.len())
            .map(|k| io.head(k).map(|g| (g, lens[k])))
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        let g = Gguf::join(heads).unwrap();
        let cfg = Config::read(&g).unwrap();
        let refs = ModelRefs::read(&g, &cfg).unwrap();
        let plan = Plan::new(&refs, &mut io).unwrap();
        let whole = model(arch, 11);
        let wg = Gguf::parse(&whole).unwrap();
        let mut held = Held {
            pool: Serial,
            kernels: &SCALAR,
            file: whole.clone(),
            cfg,
            refs: ModelRefs::read(&wg, &cfg).unwrap(),
            head: None,
        };
        let want = run(&mut held, &cfg);
        let mut joined = Held {
            pool: Serial,
            kernels: &SCALAR,
            file: laid(&p),
            cfg,
            refs: refs.clone(),
            head: None,
        };
        assert_eq!(run(&mut joined, &cfg), want, "{arch} held");
        let mut riding =
            Riding { pool: Serial, kernels: &SCALAR, cfg, refs, plan, io, experts: None };
        assert_eq!(run(&mut riding, &cfg), want, "{arch} riding");
        let streamed = riding.bytes_streamed();
        assert!(streamed > 0 && held.bytes_streamed() == 0);
        let Some(x) = cfg.experts else { continue };
        // Every expert of every layer kept: the same bits, read with less.
        let keep = Fitted { keep: vec![(0..x.count).collect(); cfg.n_layer] };
        riding.experts =
            Some(ExpertCache::load(&keep, &cfg, &riding.refs, &mut riding.io).unwrap());
        let loaded = riding.bytes_streamed();
        assert_eq!(run(&mut riding, &cfg), want, "{arch} riding fitted");
        assert!(riding.bytes_streamed() - loaded < streamed, "{arch}: the kept experts not read");
    }
}

#[test]
fn spans_past_the_parts_are_refused() {
    let p = parts("qwen3");
    let lens: Vec<u64> = p.iter().map(|b| b.len() as u64).collect();
    let mut io = Parts::new(Files(p.clone()), &lens);
    let end = Gguf::part_starts(&lens)[2] + lens[2];
    let mut out = [0u8; 8];
    assert_eq!(io.read_at(end - 4, &mut out), Err(IoError::Range));
    assert!(io.read_at(end - 8, &mut out).is_ok());
    assert_eq!(io.take().err(), Some(IoError::Device), "nothing was started");
    let mut short = Parts::new(Files(vec![p[0][..100].to_vec()]), &[lens[0]]);
    assert_eq!(
        short.read_at(50, &mut [0u8; 100]),
        Err(IoError::Range),
        "a part shorter than it was said to be"
    );
}
