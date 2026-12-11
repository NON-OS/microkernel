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
//! Reads started ahead (`tide::ahead`), on host threads: a model ridden
//! through them gives the logits of the whole file, a fitted model experts
//! read through `read_at` included; the read of the next span starts while the
//! tide still computes on this one; a failed read is the error of the tide; and
//! dropping the side of the tide ends the reader.

use super::forward::bits;
use super::split::parts;
use crate::tiny::model;
use std::sync::atomic::AtomicU32;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use tide_engine::engine::{Held, Riding, Runner};
use tide_engine::forward::Row;
use tide_engine::gguf::Gguf;
use tide_engine::kernels::SCALAR;
use tide_engine::kv::KvCache;
use tide_engine::model::{Config, ModelRefs};
use tide_engine::pool::{Park, Serial};
use tide_engine::tide::{ahead, ExpertCache, Fitted, IoError, PartRead, Parts, Plan, Prefetch};

#[derive(Default)]
struct Sleep(Mutex<()>, Condvar);

impl Park for Sleep {
    fn wait(&self, word: &AtomicU32, expected: u32) {
        let mut held = self.0.lock().unwrap();
        while word.load(std::sync::atomic::Ordering::Acquire) == expected {
            held = self.1.wait(held).unwrap();
        }
    }
    fn wake_all(&self, _: &AtomicU32) {
        let _held = self.0.lock().unwrap();
        self.1.notify_all();
    }
}

/// Parts in memory, each read sleeping `delay` and noting when it began.
struct Files(Vec<Vec<u8>>, Duration, Arc<Mutex<Vec<Instant>>>);

impl PartRead for Files {
    fn read(&mut self, part: usize, offset: u64, out: &mut [u8]) -> Result<usize, IoError> {
        self.2.lock().unwrap().push(Instant::now());
        std::thread::sleep(self.1);
        let f = self.0.get(part).ok_or(IoError::Device)?;
        let from = (offset as usize).min(f.len());
        let n = out.len().min(f.len() - from);
        out[..n].copy_from_slice(&f[from..from + n]);
        Ok(n)
    }
}

fn opened(p: Vec<Vec<u8>>, delay: Duration) -> (Parts<Files>, Arc<Mutex<Vec<Instant>>>) {
    let lens: Vec<u64> = p.iter().map(|b| b.len() as u64).collect();
    let began = Arc::new(Mutex::new(Vec::new()));
    (Parts::new(Files(p, delay, Arc::clone(&began)), &lens), began)
}

fn run(r: &mut dyn Runner, cfg: &Config) -> Vec<u32> {
    let rows: Vec<Row> = (0..4).map(|pos| Row { slot: 0, pos }).collect();
    bits(&r.run(&rows, &[4, 8, 15, 16], &mut [KvCache::f16(cfg)], &[3]).unwrap())
}

#[test]
fn a_model_ridden_through_reads_ahead_gives_the_file_s_logits() {
    for arch in ["qwen3", "qwen3moe", "deepseek2"] {
        let (mut io, _) = opened(parts(arch), Duration::ZERO);
        let heads: Vec<_> = (0..parts(arch).len()).map(|k| (io.head(k).unwrap(), 0)).collect();
        let lens: Vec<u64> = parts(arch).iter().map(|b| b.len() as u64).collect();
        let heads = heads.into_iter().zip(&lens).map(|((g, _), l)| (g, *l)).collect();
        let g = Gguf::join(heads).unwrap();
        let cfg = Config::read(&g).unwrap();
        let refs = ModelRefs::read(&g, &cfg).unwrap();
        let plan = Plan::new(&refs, &mut io).unwrap();
        let whole = model(arch, 11);
        let wg = Gguf::parse(&whole).unwrap();
        let wrefs = ModelRefs::read(&wg, &cfg).unwrap();
        let mut held =
            Held { pool: Serial, kernels: &SCALAR, file: whole, cfg, refs: wrefs, head: None };
        let want = run(&mut held, &cfg);
        let (io, reader) = ahead(io, Sleep::default());
        let thread = std::thread::spawn(move || reader.serve());
        let mut riding =
            Riding { pool: Serial, kernels: &SCALAR, cfg, refs, plan, io, experts: None };
        assert_eq!(run(&mut riding, &cfg), want, "{arch}");
        if let Some(x) = cfg.experts {
            let keep = Fitted { keep: vec![(0..x.count).collect(); cfg.n_layer] };
            riding.experts =
                Some(ExpertCache::load(&keep, &cfg, &riding.refs, &mut riding.io).unwrap());
            assert_eq!(run(&mut riding, &cfg), want, "{arch} fitted");
        }
        assert!(riding.bytes_streamed() > 0);
        drop(riding);
        thread.join().unwrap();
    }
}

#[test]
fn the_next_span_is_read_while_this_one_computes() {
    let file: Vec<u8> = (0..300u32).map(|i| i as u8).collect();
    let (parts, began) = opened(vec![file.clone()], Duration::from_millis(40));
    let (mut io, reader) = ahead(parts, Sleep::default());
    let thread = std::thread::spawn(move || reader.serve());
    io.start(0, 100);
    io.start(100, 200);
    let first = io.take().unwrap();
    assert_eq!(&first.bytes[..first.len], &file[..100]);
    // The tide computes on the first span for as long as a read takes.
    std::thread::sleep(Duration::from_millis(40));
    let computed = Instant::now();
    let second = io.take().unwrap();
    assert_eq!(&second.bytes[..second.len], &file[100..200]);
    let starts = began.lock().unwrap().clone();
    assert!(starts[1] < computed, "the second read began before the compute ended");
    io.give(first);
    io.give(second);
    io.start(250, 400);
    assert!(matches!(io.take(), Err(IoError::Device)), "a span past the file fails");
    let mut out = [0u8; 10];
    io.read_at(20, &mut out).unwrap();
    assert_eq!(&out, &file[20..30]);
    drop(io);
    thread.join().unwrap();
}

#[test]
fn a_read_across_parts_zeroes_only_the_gap_between_them() {
    let (a, b): (Vec<u8>, Vec<u8>) = ((0..5000u32).map(|i| i as u8 | 1).collect(), vec![7; 3000]);
    let starts = Gguf::part_starts(&[a.len() as u64, b.len() as u64]);
    assert!(starts[1] > a.len() as u64, "the split leaves a gap to align the second part");
    let (mut parts, _) = opened(vec![a.clone(), b.clone()], Duration::ZERO);
    let mut out = vec![0xaau8; (starts[1] + 100) as usize - 4000];
    parts.read_into(4000, &mut out).unwrap();
    let gap = (5000 - 4000)..(starts[1] as usize - 4000);
    assert_eq!(&out[..1000], &a[4000..]);
    assert!(out[gap.clone()].iter().all(|v| *v == 0), "the gap reads as zeros");
    assert_eq!(&out[gap.end..], &b[..100]);
}
